// Browser I/O only. The Rust application draws the UI and owns queue and job state.
const objects = new Map();
let nextId = 0, enabled = false, importing = false, depth = 0;
const api = wasm_bindgen;
const boot = document.getElementById("boot");
const fontName = name => /\.(otf|ttf|woff2)$/i.test(name);
function clean(path) {
  return path.normalize("NFC").split(/[\\/]/).filter(s => s && s !== "." && s !== "..")
    .map(s => s.replace(/[<>:"|?*\x00-\x1f]/g, "_")).join("/");
}
async function walk(entry, prefix, out) {
  if (entry.isFile && (!prefix || fontName(entry.name))) {
    const file = await new Promise((ok, fail) => entry.file(ok, fail));
    out.push({file, path: prefix + entry.name});
  } else if (entry.isDirectory) {
    const reader = entry.createReader();
    for (;;) {
      const children = await new Promise((ok, fail) => reader.readEntries(ok, fail));
      if (!children.length) break;
      for (const child of children) await walk(child, prefix + entry.name + "/", out);
    }
  }
}
async function ingest(load) {
  if (!enabled || importing) return;
  importing = true;
  api.reading();
  let problems = 0, message = "";
  try {
    const entries = await load();
    if (!entries.length) message = "未找到 TTF、OTF 或 WOFF2 字体";
    for (const {file, path} of entries) {
      try {
        const [from, to] = await identify(file);
        const id = ++nextId;
        objects.set(id, {file, from});
        api.add_file(id, clean(path || file.webkitRelativePath || file.name), file.size, from, to);
      } catch (e) {
        if (!problems++) message = file.name + " · " + e.message;
      }
    }
  } catch (e) { message = "导入失败 · " + e.message; }
  finally {
    importing = false;
    api.imported(problems ? problems + " 项未导入　" + message : message);
  }
}
for (const id of ["files", "folder"]) {
  const input = document.getElementById(id);
  input.onchange = () => {
    const files = Array.from(input.files);
    input.value = "";
    if (files.length) ingest(() => files.filter(f => id === "files" || fontName(f.name)).map(file => ({file})));
  };
}
window.addEventListener("dragenter", e => {
  if (!e.dataTransfer.types.includes("Files")) return;
  e.preventDefault();
  if (enabled && depth++ === 0) api.drag(true);
});
window.addEventListener("dragover", e => {
  e.preventDefault();
  e.dataTransfer.dropEffect = enabled ? "copy" : "none";
});
window.addEventListener("dragleave", () => {
  if (depth && --depth === 0) api.drag(false);
});
window.addEventListener("drop", e => {
  e.preventDefault();
  if (depth) api.drag(false);
  depth = 0;
  const entries = Array.from(e.dataTransfer.items || [], i => i.webkitGetAsEntry?.()).filter(Boolean);
  const files = Array.from(e.dataTransfer.files);
  ingest(async () => {
    if (!entries.length) return files.map(file => ({file}));
    const out = [];
    for (const entry of entries) await walk(entry, "", out);
    return out;
  });
});
function download(blob, name) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 60000);
}
window.FC = {
  status(message) { document.getElementById("state").textContent = message; },
  availability(ok) { enabled = ok; boot.remove(); },
  pick(folder) { document.getElementById(folder ? "folder" : "files").click(); },
  release(id) { objects.get(id)?.preview?.abort(); objects.delete(id); },
  async read(id) {
    const rec = objects.get(id);
    let bytes = new Uint8Array();
    try {
      if (rec.file.size <= 64 * 1024 ** 2) {
        rec.preview = new AbortController();
        if (rec.from === "WOFF2") {
          const header = new DataView(await rec.file.slice(0,48).arrayBuffer());
          if (header.getUint32(16) <= 64 * 1024 ** 2)
            bytes = (await convert(rec.file, rec.preview.signal)).bytes;
        } else bytes = new Uint8Array(await rec.file.arrayBuffer());
      }
    } catch { /* A preview failure does not prevent conversion. */ }
    await Promise.resolve();
    api.previewed(id, objects.has(id) && bytes.length <= 64 * 1024 ** 2 ? bytes : new Uint8Array());
  },
  async convert(id) {
    const rec = objects.get(id);
    const ctrl = rec.job = new AbortController();
    try {
      const {bytes} = await convert(rec.file, ctrl.signal);
      if (ctrl.signal.aborted) return;
      rec.result = new Blob([bytes], {type:"application/octet-stream"});
      api.converted(id, bytes.byteLength, "");
    } catch (error) {
      if (!ctrl.signal.aborted) api.converted(id, 0, error.message);
    }
  },
  abort(id) { objects.get(id)?.job?.abort(); },
  save(id, name) { download(objects.get(id).result, name); },
  async archive(ids, paths) {
    try {
      const names = paths.split("\n");
      const entries = Array.from(ids,(id,i) => ({output:names[i], result:objects.get(id).result}));
      download(await zip(entries, () => {}), "Font-Converter.zip");
      api.archived("");
    } catch (error) { api.archived(error.message); }
  }
};
api({module_or_path: window.fcOffline?.studio() || "./studio_bg.wasm"}).catch(error => {
  boot.textContent = "加载失败，请刷新页面重试";
  console.error(error);
});
