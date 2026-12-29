"""Build the shared CPUI app for the browser, plus its local WOFF2 worker."""

import argparse
import hashlib
import os
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from shutil import copyfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
DIST = HERE / "dist"
TARGET = ROOT / "target" / "web"
NOTICES = (
    ROOT / "app/assets/NotoSansSC-OFL.txt",
    ROOT / "licenses/CPUI-LICENSE.txt",
    ROOT / "licenses/CPUI-NOTICE.txt",
    HERE / "wasm-bindgen-MIT.txt",
)
LICENSE_FILES = (
    "LICENSE.txt",
    "woff2-LICENSE.txt",
    "brotli-LICENSE.txt",
    *(p.name for p in NOTICES),
)
SITE_FILES = (
    "index.html",
    "bridge.js",
    "studio.js",
    "worker.js",
    "studio_bg.wasm",
    "codec.wasm",
    "logo.png",
    *LICENSE_FILES,
)


def build_codec(sdk):
    woff = ROOT / "vendor/woff2"
    brotli = ROOT / "vendor/brotli/c"
    obj = TARGET / "codec"
    obj.mkdir(parents=True, exist_ok=True)
    DIST.mkdir(exist_ok=True)
    sources = [ROOT / "engine/native/codec.cc"]
    sources.extend(
        woff / "src" / (name + ".cc")
        for name in (
            "table_tags",
            "variable_length",
            "woff2_common",
            "font",
            "glyph",
            "normalize",
            "transform",
            "woff2_enc",
            "woff2_dec",
            "woff2_out",
        )
    )
    for part in ("enc", "dec", "common"):
        sources.extend(sorted((brotli / part).glob("*.c")))
    includes = [
        "-I" + str(d) for d in (woff / "include", woff / "src", brotli / "include")
    ]

    def compile_one(source):
        out = obj / ("-".join(source.relative_to(ROOT).parts) + ".o")
        cpp = source.suffix == ".cc"
        compiler = sdk / "bin" / ("clang++" if cpp else "clang")
        args = ["-std=c++11", "-fno-exceptions"] if cpp else []
        if source.name == "codec.cc":
            args[-1] = (
                "-fexceptions"  # Parse the shared native boundary with its catch clauses.
            )
        subprocess.run(
            [compiler, "-O3", *args, *includes, "-c", source, "-o", out], check=True
        )
        return out

    with ThreadPoolExecutor(max_workers=min(os.cpu_count() or 1, 8)) as pool:
        objects = list(pool.map(compile_one, sources))
    subprocess.run(
        [
            sdk / "bin/clang++",
            "-mexec-model=reactor",
            "-Wl,--strip-all",
            "-Wl,--export=malloc,--export=fc_capacity,--export=fc_convert",
            "-Wl,--max-memory=536870912",
            *objects,
            "-o",
            DIST / "codec.wasm",
        ],
        check=True,
    )


def build(sdk):
    DIST.mkdir(exist_ok=True)
    if sdk:
        build_codec(sdk.resolve())
    elif not (DIST / "codec.wasm").is_file():
        raise SystemExit("First build requires --sdk PATH_TO_WASI_SDK")
    tool = "wasm-bindgen.exe" if sys.platform == "win32" else "wasm-bindgen"
    local = ROOT / "tools" / tool
    bindgen = os.environ.get("WASM_BINDGEN") or (
        str(local) if local.exists() else shutil.which(tool)
    )
    if not bindgen:
        raise SystemExit("Install wasm-bindgen-cli 0.2.131 or set WASM_BINDGEN")
    target = "wasm32-unknown-unknown"
    subprocess.run(
        [
            "cargo",
            "build",
            "--locked",
            "--release",
            "--target",
            target,
            "-p",
            "font-converter",
            "--target-dir",
            "target",
        ],
        cwd=ROOT,
        # Keep target_features for wasm-bindgen. Native releases can strip symbols.
        env={**os.environ, "CARGO_PROFILE_RELEASE_STRIP": "debuginfo"},
        check=True,
    )
    subprocess.run(
        [
            bindgen,
            "--target",
            "no-modules",
            "--no-typescript",
            "--out-dir",
            str(DIST),
            "--out-name",
            "studio",
            str(ROOT / "target" / target / "release" / "font-converter.wasm"),
        ],
        check=True,
    )
    copyfile(ROOT / "assets/icons/icon.png", DIST / "logo.png")
    for path in (*NOTICES, HERE / "worker.js"):
        copyfile(path, DIST / path.name)
    for pkg in ["woff2", "brotli"]:
        copyfile(ROOT / "vendor" / pkg / "LICENSE", DIST / (pkg + "-LICENSE.txt"))
    copyfile(ROOT / "LICENSE", DIST / "LICENSE.txt")

    def version(name):
        return (
            name + "?v=" + hashlib.sha256((DIST / name).read_bytes()).hexdigest()[:12]
        )

    bridge = "\n".join(
        (HERE / name).read_text(encoding="utf-8")
        for name in ("font.js", "zip.js", "bridge.js")
    )
    for name in ["codec.wasm", "worker.js", "studio_bg.wasm"]:
        bridge = bridge.replace('"./' + name + '"', '"./' + version(name) + '"')
    (DIST / "bridge.js").write_bytes(bridge.encode())
    html = (HERE / "index.html").read_text(encoding="utf-8")
    for name in ["studio.js", "bridge.js"]:
        html = html.replace('src="' + name + '"', 'src="' + version(name) + '"')
    (DIST / "index.html").write_bytes(html.encode())
    print(DIST)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--sdk", type=Path, help="WASI SDK root, omit for UI-only rebuild"
    )
    build(parser.parse_args().sdk)
