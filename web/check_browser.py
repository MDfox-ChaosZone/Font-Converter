"""Exercise the GPUI controls and validate real downloaded files on localhost."""

import argparse
import io
import os
import tempfile
import time
from itertools import groupby
from pathlib import Path

from fontTools.ttLib import TTFont
from PIL import Image, ImageChops
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
URL = os.environ.get("FONT_WEB_URL", "http://127.0.0.1:8137").rstrip("/")
BLUE = (36, 94, 166)


def button_center(page, label):
    # Project the blue background onto the x-axis. Letters interrupt a single
    # scanline, but the padding above and below them spans the whole button.
    deadline = time.monotonic() + 10
    index = int(label == "Download")
    while time.monotonic() < deadline:
        image = Image.open(io.BytesIO(page.screenshot())).convert("RGB")
        red, green, blue = ImageChops.difference(image, Image.new("RGB", image.size, BLUE)).split()
        mask = ImageChops.lighter(ImageChops.lighter(red, green), blue).point(
            lambda value: 255 if value == 0 else 0
        )
        columns, _ = mask.getprojection()
        buttons = []
        for painted, group in groupby(range(image.width), key=columns.__getitem__):
            if painted:
                span = list(group)
                if len(span) > 45:
                    buttons.append((span[0], span[-1] + 1))
        if len(buttons) > index:
            left, right = buttons[index]
            _, top, _, bottom = mask.crop((left, 0, right, image.height)).getbbox()
            return (left + right) // 2, (top + bottom) // 2
    raise AssertionError(f"{label} is not painted as enabled")


def click(page, label):
    page.mouse.click(*button_center(page, label))


def select(page, path):
    with page.expect_file_chooser(timeout=6000) as opened:
        click(page, "Choose font")
    opened.value.set_files(path)
    page.wait_for_function("!fontConverter.pending()")


def convert(page, path, directory):
    select(page, path)
    assert page.evaluate("fontConverter.ready()"), page.evaluate(
        "fontConverter.status()"
    )
    with page.expect_download(timeout=6000) as event:
        click(page, "Download")
    result = directory / event.value.suggested_filename
    event.value.save_as(result)
    return result


def verify(browser, directory):
    page = browser.new_page(viewport={"width": 900, "height": 520})
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    requests = []
    page.on("request", lambda r: requests.append((r.method, r.url)))
    page.goto(f"{URL}/", wait_until="commit")
    button_center(page, "Choose font")
    assert not any(url.endswith("/codec.wasm") for _, url in requests)
    bad = directory / "invalid.ttf"
    bad.write_bytes(b"not a font")
    select(page, bad)
    assert not page.evaluate("fontConverter.ready()")
    assert "Choose a TTF" in page.evaluate("fontConverter.status()")
    for name in ("Abel-Regular.ttf", "SourceCodePro-Regular.otf"):
        source = ROOT / "tests/fixtures" / name
        encoded = convert(page, source, directory)
        assert encoded.suffix == ".woff2" and encoded.read_bytes()[:4] == b"wOF2"
        decoded = convert(page, encoded, directory)
        assert decoded.name == name
        with TTFont(source) as a, TTFont(decoded) as b:
            assert a.getBestCmap() == b.getBestCmap()
            assert a.getGlyphOrder() == b.getGlyphOrder()
            assert a["hmtx"].metrics == b["hmtx"].metrics
    assert not errors, errors
    assert all(
        method == "GET" and url.startswith(URL + "/") for method, url in requests
    ), requests
    page.context.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--browser", choices=["chromium", "firefox"], default="chromium"
    )
    args = parser.parse_args()
    with sync_playwright() as pw, tempfile.TemporaryDirectory() as tmp:
        if args.browser == "firefox":
            browser = pw.firefox.launch()
        else:
            browser = pw.chromium.launch(
                executable_path=os.environ.get("CHROMIUM_PATH"),
                args=["--enable-unsafe-swiftshader"],
            )
        verify(browser, Path(tmp))
        print(args.browser, browser.version)
        browser.close()
