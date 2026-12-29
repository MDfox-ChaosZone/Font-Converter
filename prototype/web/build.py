"""Build the shared CPUI app for the browser, plus its local WOFF2 worker."""

import argparse
import hashlib
import importlib.util
import os
import shutil
import subprocess
import sys
from pathlib import Path
from shutil import copyfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
DIST = HERE / "dist"
LEGACY = ROOT / "web"


def build(sdk):
    DIST.mkdir(exist_ok=True)
    if sdk:
        spec = importlib.util.spec_from_file_location(
            "codec_build", LEGACY / "build.py"
        )
        builder = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(builder)
        builder.DIST = DIST
        builder.TARGET = HERE.parent / "target" / "web"
        builder.build_codec(sdk.resolve())
    elif not (DIST / "codec.wasm").is_file():
        raise SystemExit("First build requires --sdk PATH_TO_WASI_SDK")
    project = HERE.parent
    tool = "wasm-bindgen.exe" if sys.platform == "win32" else "wasm-bindgen"
    local = project / "target" / "tools" / tool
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
            "--target-dir",
            "target",
        ],
        cwd=project,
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
            str(project / "target" / target / "release" / "font-converter-3.wasm"),
        ],
        check=True,
    )
    for name in [
        "logo.png",
        "NotoSansSC-OFL.txt",
        "CPUI-LICENSE.txt",
        "CPUI-NOTICE.txt",
        "wasm-bindgen-MIT.txt",
    ]:
        copyfile(HERE / name, DIST / name)
    copyfile(LEGACY / "worker.js", DIST / "worker.js")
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
