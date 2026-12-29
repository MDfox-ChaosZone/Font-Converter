"""Package the same CPUI build as a static web site and standalone offline file."""

import base64
import gzip
import hashlib
import json
import zipfile
from html import escape

from build import DIST, HERE, ROOT, build


def b64(data):
    return base64.b64encode(data).decode("ascii")


def compressed(name):
    return b64(gzip.compress((DIST / name).read_bytes(), compresslevel=9, mtime=0))


def offline():
    html = (HERE / "index.html").read_text(encoding="utf8")
    html = html.replace(
        'href="logo.png"',
        'href="data:image/png;base64,' + b64((DIST / "logo.png").read_bytes()) + '"',
    )
    notices = "\n\n".join(
        p.name + "\n" + p.read_text(encoding="utf8") for p in sorted(DIST.glob("*.txt"))
    )
    html = html.replace(
        "<body>", '<body>\n<template id="licenses">' + escape(notices) + "</template>"
    )
    worker = json.dumps((DIST / "worker.js").read_text(encoding="utf8"))
    scripts = [
        """function unpack(s){
  const bytes = Uint8Array.fromBase64 ? Uint8Array.fromBase64(s) : Uint8Array.from(atob(s), c=>c.charCodeAt(0));
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'));
  return new Response(stream).arrayBuffer();
}""",
        "window.fcOffline={",
        f"worker:URL.createObjectURL(new Blob([{worker}],{{type:'text/javascript'}})),",
        "studio:()=>unpack('" + compressed("studio_bg.wasm") + "'),",
        "codec:()=>unpack('" + compressed("codec.wasm") + "')};",
        (DIST / "studio.js").read_text(encoding="utf8"),
        (DIST / "bridge.js").read_text(encoding="utf8"),
    ]
    js = "\n".join(scripts).replace("</script", "<\\/script")
    digest = b64(hashlib.sha256(js.encode()).digest())
    html = html.replace("script-src 'self'", "script-src 'sha256-" + digest + "'")
    return (
        html[: html.index("<script src=")]
        + "<script>"
        + js
        + "</script>\n</body></html>"
    )


if __name__ == "__main__":
    build(None)
    dest = ROOT / "dist"
    dest.mkdir(exist_ok=True)
    (dest / "Font-Converter-3.0-offline.html").write_bytes(offline().encode())
    with zipfile.ZipFile(
        dest / "Font-Converter-3.0-web.zip", "w", zipfile.ZIP_DEFLATED, compresslevel=9
    ) as z:
        for p in sorted(DIST.iterdir()):
            if p.is_file():
                z.write(p, p.name)
    print(dest)
