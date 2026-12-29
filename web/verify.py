"""Browser-level release checks. Run after build.py and package_web.py."""

import io
import os
import tempfile
from pathlib import Path
from zipfile import ZipFile

from fontTools.ttLib import TTFont
from playwright.sync_api import expect, sync_playwright

HERE = Path(__file__).resolve().parent
BASE = os.environ.get("FONT_WEB_URL", "http://127.0.0.1:8137/")
OFFLINE = (HERE.parent / "dist/Font-Converter-3.0-offline.html").as_uri()
FIXTURES = HERE.parent / "tests" / "fixtures"
ASSETS = HERE.parent / "app" / "assets"
INPUTS = [
    ASSETS / "fraunces.ttf",
    ASSETS / "manrope.ttf",
    ASSETS / "lobster.ttf",
    FIXTURES / "SourceCodePro-Regular.otf",
    FIXTURES / "Abel-Regular.ttf",
]
SHOTS = HERE / "shots"


def compare(original, data):
    with TTFont(original) as a, TTFont(io.BytesIO(data)) as b:
        assert a.getBestCmap() == b.getBestCmap()
        assert a.getGlyphOrder() == b.getGlyphOrder()
        assert a["hmtx"].metrics == b["hmtx"].metrics
        if "fvar" in a:

            def axes(font):
                return [
                    (x.axisTag, x.minValue, x.defaultValue, x.maxValue)
                    for x in font["fvar"].axes
                ]

            assert axes(a) == axes(b)


def verify(browser, url, dir, shots=False):
    page = browser.new_page(viewport={"width": 1060, "height": 730})
    page.set_default_timeout(9000)
    errors = []
    requests = []
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.on(
        "request",
        lambda r: requests.append(r.url) if r.url.startswith("http") else None,
    )
    page.on(
        "console",
        lambda msg: errors.append(msg.text[:200]) if msg.type == "error" else None,
    )
    page.goto(url)
    state = page.locator("#state")

    def check(msg):
        expect(state).to_contain_text(msg, timeout=16000)

    def resize(w, h):
        page.set_viewport_size({"width": w, "height": h})
        expect(page.locator("canvas")).to_have_attribute("width", str(w))
        expect(page.locator("canvas")).to_have_attribute("height", str(h))
        page.wait_for_timeout(200)
        assert page.evaluate("document.documentElement.scrollHeight === innerHeight")

    def shot(name):
        if shots:
            page.mouse.move(2, 2)
            page.wait_for_timeout(250)
            page.screenshot(path=SHOTS / (name + ".png"))

    def click(x, y, delay=180):
        page.mouse.click(x, y)
        page.wait_for_timeout(delay)

    def pick(paths, folder=False):
        with page.expect_file_chooser() as fc:
            click(610 if folder else 450, 560)
        fc.value.set_files(paths)

    def download():
        with page.expect_download() as dl:
            click(855, 665)
        return dl.value.suggested_filename, dl.value.path().read_bytes()

    def clear():
        click(641, 129)
        check("拖入字体或文件夹")

    try:
        check("拖入字体或文件夹")
        assert not any("codec.wasm" in req for req in requests)
        expect(page.locator("canvas#cpui")).to_have_count(1)
        expect(page.locator("button,footer,dialog")).to_have_count(0)
        shot("home")
        click(971, 34)
        shot("settings")
        page.keyboard.press("Escape")
        page.wait_for_timeout(300)
        click(1017, 34)
        shot("about")
        page.keyboard.press("Escape")
        page.wait_for_timeout(300)
        resize(892, 856)
        shot("preview")
        resize(390, 844)
        shot("phone-home")
        resize(1060, 730)
        pick(INPUTS)
        check("共 5 项")
        check("输出 fraunces.woff2")
        page.wait_for_timeout(500)
        shot("queue")
        click(999, 130, 850)
        click(380, 329, 250)
        page.keyboard.press("Control+a")
        page.keyboard.type("Modern", delay=65)
        page.mouse.move(689, 450)
        page.mouse.down()
        page.mouse.move(411, 450, steps=16)
        page.mouse.up()
        page.wait_for_timeout(300)
        shot("edit")
        click(611, 580, 320)
        click(924, 34)
        shot("dark")
        click(924, 34)
        click(137, 382)
        check("已选 lobster.ttf")
        for w, h in [(320, 650), (768, 640), (390, 844)]:
            resize(w, h)
            shot("phone" if w == 390 else "size-" + str(w))
        resize(1060, 730)
        click(850, 665)
        check("已完成 5")
        shot("done")
        name, data = download()
        assert name == "Font-Converter.zip"
        with ZipFile(io.BytesIO(data)) as z:
            assert z.testzip() is None and len(z.namelist()) == 5
            for f in INPUTS:
                compare(f, z.read(f.stem + ".woff2"))
            otf = z.read("SourceCodePro-Regular.woff2")
        clear()
        bad = dir / "invalid.ttf"
        bad.write_bytes(b"bad")
        pick(bad)
        check("未导入")
        click(1015, 87)
        page.locator("#files").set_input_files(
            {"name": "pro.woff2", "mimeType": "font/woff2", "buffer": otf}
        )
        check("输出 pro.otf")
        click(850, 665)
        check("已完成 1")
        name, data = download()
        assert name == "pro.otf"
        compare(FIXTURES / "SourceCodePro-Regular.otf", data)
        clear()
        if url == BASE:
            one = dir / "测试.ttf"
            two = dir / "测试.otf"
            one.write_bytes(INPUTS[4].read_bytes())
            two.write_bytes(INPUTS[3].read_bytes())
            page.locator("canvas").drop({"files": [one, two]})
            check("失败 2")
            shot("conflict")
            click(656, 253)
            check("共 1 项")
            with page.expect_file_chooser() as fc:
                click(498, 119)
            fc.value.set_files(two)
            check("失败 2")
            click(868, 678)
            check("待转换 2")
            click(850, 665)
            check("已完成 2")
            with ZipFile(io.BytesIO(download()[1])) as z:
                assert sorted(z.namelist()) == sorted(["测试.woff2", "测试 (2).woff2"])
            clear()
            nested = dir / "字体" / "abc"
            nested.mkdir(parents=True, exist_ok=True)
            (nested / "阿贝.ttf").write_bytes(one.read_bytes())
            (nested / "代码.otf").write_bytes(two.read_bytes())
            pick(nested.parent, True)
            check("待转换 2")
            click(855, 665)
            check("已完成 2")
            with ZipFile(io.BytesIO(download()[1])) as z:
                assert sorted(z.namelist()) == sorted(
                    ["字体/abc/阿贝.woff2", "字体/abc/代码.woff2"]
                )
            clear()
            pick(INPUTS)
            check("待转换 5")
            click(855, 665, 65)
            click(855, 665)
            check("已取消 ")
            assert "已取消 0" not in state.inner_text()
            click(855, 665)
            check("已完成 5")
            click(645, 127)
            shot("discard")
            click(680, 399)
            check("拖入字体或文件夹")
            assert sum("codec.wasm" in req for req in requests) == 1
        assert not errors, errors
        assert all(req.startswith(BASE) for req in requests)
        if url == OFFLINE:
            assert not requests
        print(
            "PASS",
            browser.browser_type.name,
            url[:14],
            len(requests),
            "HTTP requests",
            flush=True,
        )
    except Exception:
        print(errors, state.inner_text(), flush=True)
        page.screenshot(path=SHOTS / "error.png", full_page=True)
        raise
    finally:
        page.context.close()


if __name__ == "__main__":
    SHOTS.mkdir(exist_ok=True)
    with sync_playwright() as pw, tempfile.TemporaryDirectory() as temp:
        for kind in [pw.chromium, pw.firefox]:
            browser = kind.launch()
            for url in [BASE, OFFLINE]:
                verify(
                    browser, url, Path(temp), kind.name == "chromium" and url == BASE
                )
            browser.close()
