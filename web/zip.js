// Store already-compressed font bytes as ZIP32 entries, without deflating them again.
const crcTable = Uint32Array.from({ length: 256 }, (_, n) => {
  for (let i = 0; i < 8; i++) n = (n >>> 1) ^ (n & 1 ? 0xedb88320 : 0);
  return n;
});
async function crc32(blob) {
  let crc = 0xffffffff;
  for (let p = 0; p < blob.size; p += 1024 * 1024) {
    const chunk = new Uint8Array(await blob.slice(p, p + 1024 * 1024).arrayBuffer());
    for (let i = 0; i < chunk.length; i++) crc = crcTable[(crc ^ chunk[i]) & 255] ^ (crc >>> 8);
  }
  return (crc ^ 0xffffffff) >>> 0;
}
function record(...values) {
  const bytes = new Uint8Array(values.reduce((t, v) => t + (Array.isArray(v) ? 4 : 2), 0));
  const view = new DataView(bytes.buffer);
  let p = 0;
  for (const n of values) {
    if (Array.isArray(n)) {
      view.setUint32(p, n[0], true);
      p += 4;
    } else {
      view.setUint16(p, n, true);
      p += 2;
    }
  }
  return bytes;
}
async function zip(entries, progress) {
  const body = [],
    index = [],
    enc = new TextEncoder(),
    date = new Date();
  const day = ((date.getFullYear() - 1980) << 9) | ((date.getMonth() + 1) << 5) | date.getDate();
  const time = (date.getHours() << 11) | (date.getMinutes() << 5) | (date.getSeconds() >> 1);
  const count = entries.length;
  const limit = () => {
    throw Error("超出 ZIP32 容量，请逐个下载或分批转换");
  };
  if (count >= 65535) limit();
  let offset = 0,
    length = 0,
    n = 0;
  for (const { output, result } of entries) {
    const name = enc.encode(output);
    if (name.length > 65535 || offset + length + result.size + 76 + name.length * 2 >= 0xffffffff)
      limit();
    progress(++n, count);
    const fields = [
      20,
      0x800,
      0,
      time,
      day,
      [await crc32(result)],
      [result.size],
      [result.size],
      name.length,
      0,
    ];
    const local = record([0x04034b50], ...fields);
    const end = record([0x02014b50], 20, ...fields, 0, 0, 0, [0], [offset]);
    body.push(local, name, result);
    index.push(end, name);
    offset += local.length + name.length + result.size;
    length += end.length + name.length;
  }
  return new Blob([...body, ...index, record([0x06054b50], 0, 0, count, count, [length], [offset], 0)], {
    type: "application/zip",
  });
}
