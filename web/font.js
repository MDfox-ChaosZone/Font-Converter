const tag = (v, p) => String.fromCharCode(...new Uint8Array(v.buffer, v.byteOffset + p, 4));
const sfnt = (t) => (t === "OTTO" ? "OTF" : t === "\x00\x01\x00\x00" || t === "true" ? "TTF" : "");
async function identify(file) {
  if (file.size > 256 * 1024 ** 2) throw Error("超过 256 MiB");
  const v = new DataView(await file.slice(0, 48).arrayBuffer());
  if (v.byteLength < 12) throw Error("字体文件不完整");
  const kind = tag(v, 0);
  if (kind === "wOF2" && v.byteLength === 48 && sfnt(tag(v, 4))) {
    if (v.getUint32(16) > 128 * 1024 ** 2) throw Error("解压后超过 128 MiB");
    return ["WOFF2", sfnt(tag(v, 4))];
  }
  if (sfnt(kind)) return [sfnt(kind), "WOFF2"];
  throw Error(kind === "ttcf" ? "不支持字体集合" : kind === "wOFF" ? "不支持 WOFF1" : "无效的字体格式");
}
// Compile once per page, then give each job its own Worker and WebAssembly memory.
let modulePromise;
async function compileCodec() {
  if (window.fcOffline) return WebAssembly.compile(await window.fcOffline.codec());
  const response = await fetch("./codec.wasm");
  if (!response.ok) throw Error("无法加载转换引擎");
  return WebAssembly.compile(await response.arrayBuffer());
}
async function convert(file, signal) {
  modulePromise ??= compileCodec().catch((error) => {
    modulePromise = null;
    throw error;
  });
  const module = await modulePromise;
  return new Promise((resolve, reject) => {
    signal.throwIfAborted();
    const worker = new Worker(window.fcOffline?.worker || "./worker.js");
    const stop = () => finish(reject, signal.reason);
    function finish(cb, data) {
      signal.removeEventListener("abort", stop);
      worker.terminate();
      cb(data);
    }
    signal.addEventListener("abort", stop, { once: true });
    worker.onerror = (e) => finish(reject, Error(e.message || "无法启动转换器"));
    worker.onmessageerror = () => finish(reject, Error("转换结果读取失败"));
    worker.onmessage = ({ data }) =>
      data.error ? finish(reject, Error(data.error)) : finish(resolve, data);
    try {
      worker.postMessage({ file, module });
    } catch (e) {
      finish(reject, e);
    }
  });
}
