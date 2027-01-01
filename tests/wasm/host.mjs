// Node host for the freestanding wasm32 octo module (D029).
// Instantiates with zero imports and exercises the C ABI from JS:
// - Int <-> i64 (JS BigInt), Bool <-> i32 (JS number)
// - Str params are CStr byval flattened to (ptr i32, len i64)
// - Str returns use a caller-provided 16-byte CStr out buffer (sret):
//   pointer at offset 0 (i32), length at offset 8 (i64, little-endian)
// - returned Str buffers are caller-owned and freed with octo_free
// - List[Int]/List[Bool]/List[Str] params transfer ownership of the element
//   array (and each CStr buffer for List[Str]); returns are caller-owned

import fs from "node:fs";

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error("usage: host.mjs <module.wasm>");
  process.exit(2);
}

const encoder = new TextEncoder();
const decoder = new TextDecoder();
const module = new WebAssembly.Module(fs.readFileSync(wasmPath));
const imports = WebAssembly.Module.imports(module);
if (imports.length !== 0) {
  throw new Error(`expected zero imports, got ${JSON.stringify(imports)}`);
}
const instance = await WebAssembly.instantiate(module, {});
const e = instance.exports;
function dv() {
  return new DataView(e.memory.buffer);
}

function check(condition, what) {
  if (!condition) {
    throw new Error(`check failed: ${what}`);
  }
}

for (const name of [
  "memory",
  "octo_alloc",
  "octo_free",
  "octo_runtime_finish",
  "wasm_add",
  "wasm_flag",
  "wasm_greet",
  "wasm_lit",
  "wasm_eq",
  "wasm_overflow",
]) {
  check(name in e, `missing export ${name}`);
}

function allocString(text) {
  const encoded = encoder.encode(text);
  const ptr = e.octo_alloc(BigInt(encoded.length));
  new Uint8Array(e.memory.buffer, ptr, encoded.length).set(encoded);
  return { ptr, len: encoded.length };
}

function readCStr(out) {
  const view = new DataView(e.memory.buffer);
  const ptr = view.getInt32(out, true);
  const len = Number(view.getBigInt64(out + 8, true));
  const text = decoder.decode(new Uint8Array(e.memory.buffer, ptr, len));
  return { ptr, len, text };
}

function readCList(out) {
  const view = new DataView(e.memory.buffer);
  return {
    ptr: view.getInt32(out, true),
    len: Number(view.getBigInt64(out + 8, true)),
  };
}

function allocInts(values) {
  const ptr = e.octo_alloc(BigInt(values.length * 8));
  const view = new DataView(e.memory.buffer);
  values.forEach((value, index) => view.setBigInt64(ptr + index * 8, BigInt(value), true));
  return { ptr, len: values.length };
}

function allocBools(values) {
  const ptr = e.octo_alloc(BigInt(values.length || 1));
  const bytes = new Uint8Array(e.memory.buffer, ptr, values.length);
  values.forEach((value, index) => {
    bytes[index] = value ? 1 : 0;
  });
  return { ptr, len: values.length };
}

function allocStrList(values) {
  const ptr = e.octo_alloc(BigInt(values.length * 16));
  values.forEach((text, index) => {
    const element = allocString(text);
    const view = new DataView(e.memory.buffer);
    view.setInt32(ptr + index * 16, element.ptr, true);
    view.setBigInt64(ptr + index * 16 + 8, BigInt(element.len), true);
  });
  return { ptr, len: values.length };
}

function readStrList(out) {
  const list = readCList(out);
  const entries = [];
  for (let index = 0; index < list.len; index += 1) {
    const view = new DataView(e.memory.buffer);
    const ptr = view.getInt32(list.ptr + index * 16, true);
    const len = Number(view.getBigInt64(list.ptr + index * 16 + 8, true));
    const text = decoder.decode(new Uint8Array(e.memory.buffer, ptr, len));
    entries.push({ ptr, len, text });
  }
  return { ...list, entries };
}

function readCOption(out) {
  const view = new DataView(e.memory.buffer);
  return {
    tag: Number(view.getBigInt64(out, true)),
    payload: Number(view.getBigInt64(out + 8, true)),
  };
}

function readCOptionStr(out) {
  const view = new DataView(e.memory.buffer);
  const tag = Number(view.getBigInt64(out, true));
  const ptr = view.getInt32(out + 8, true);
  const len = Number(view.getBigInt64(out + 16, true));
  const text = tag === 0
    ? decoder.decode(new Uint8Array(e.memory.buffer, ptr, len))
    : "";
  return { tag, ptr, len, text };
}

function readCResultStr(out) {
  const view = new DataView(e.memory.buffer);
  const tag = Number(view.getBigInt64(out, true));
  const ptr = view.getInt32(out + 8, true);
  const len = Number(view.getBigInt64(out + 16, true));
  const text = len === 0
    ? ""
    : decoder.decode(new Uint8Array(e.memory.buffer, ptr, len));
  return { tag, ptr, len, text };
}

function readCMono(out) {
  const view = new DataView(e.memory.buffer);
  return {
    tag: Number(view.getBigInt64(out, true)),
    a: Number(view.getBigInt64(out + 8, true)),
    b: Number(view.getBigInt64(out + 16, true)),
  };
}

function readCOptionList(out) {
  const view = new DataView(e.memory.buffer);
  return {
    tag: Number(view.getBigInt64(out, true)),
    ptr: view.getInt32(out + 8, true),
    len: Number(view.getBigInt64(out + 16, true)),
  };
}


function allocEnumRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 16));
  rows.forEach((row, index) => {
    const base = ptr + index * 16;
    dv().setBigInt64(base, BigInt(row[0]), true);
    dv().setBigInt64(base + 8, BigInt(row[1]), true);
  });
  return { ptr, len: rows.length };
}

function readEnumRows(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 16;
    const tag = Number(dv().getBigInt64(base, true));
    const payload = Number(dv().getBigInt64(base + 8, true));
    rows.push([tag, payload]);
  }
  if (list.ptr) e.octo_free(list.ptr);
  return rows;
}

function showEnumRows(rows) {
  return rows.map((row) => `[${row[0]},${row[1]}]`).join(";");
}

function readCEnumValue(out) {
  const view = new DataView(e.memory.buffer);
  return {
    tag: Number(view.getBigInt64(out, true)),
    payload: Number(view.getBigInt64(out + 8, true)),
  };
}

function readCEnumAffine(out) {
  const view = new DataView(e.memory.buffer);
  return {
    tag: Number(view.getBigInt64(out, true)),
    payload: Number(view.getBigInt64(out + 8, true)),
    len: Number(view.getBigInt64(out + 16, true)),
  };
}

function allocAffineEnumRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 24));
  rows.forEach((row, index) => {
    const base = ptr + index * 24;
    const view = new DataView(e.memory.buffer);
    view.setBigInt64(base, BigInt(row[0]), true);
    view.setBigInt64(base + 8, BigInt(row[1]), true);
    view.setBigInt64(base + 16, BigInt(row[2]), true);
  });
  return { ptr, len: rows.length };
}

function readAffineEnumRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 24;
    const view = new DataView(e.memory.buffer);
    const tag = Number(view.getBigInt64(base, true));
    const payload = Number(view.getBigInt64(base + 8, true));
    const len = Number(view.getBigInt64(base + 16, true));
    rows.push({ tag, payload, len });
  }
  return rows;
}

function affineRowText(row) {
  if ((row.tag !== 3 && row.tag !== 4) || row.len === 0) return "";
  return decoder.decode(new Uint8Array(e.memory.buffer, row.payload, row.len));
}

function showAffineRow(row) {
  if (row.tag === 3 || row.tag === 4) {
    return `[${row.tag},${affineRowText(row)}]`;
  }
  return `[${row.tag},${row.payload},${row.len}]`;
}

function freeAffineRow(row) {
  if ((row.tag === 3 || row.tag === 4) && row.payload) {
    e.octo_free(row.payload);
  }
}

function readCStructAffineRec(out) {
  const view = new DataView(e.memory.buffer);
  const id = Number(view.getBigInt64(out, true));
  const ptr = Number(view.getBigInt64(out + 8, true));
  const len = Number(view.getBigInt64(out + 16, true));
  const text = len === 0 ? "" : decoder.decode(new Uint8Array(e.memory.buffer, ptr, len));
  return { id, ptr, len, text };
}

function showRec(row) {
  return `${row.id}:${row.text}`;
}

function freeRec(row) {
  if (row.ptr) e.octo_free(row.ptr);
}

function allocRecRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 24));
  rows.forEach((row, index) => {
    const s = allocString(row[1]);
    const base = ptr + index * 24;
    const view = new DataView(e.memory.buffer);
    view.setBigInt64(base, BigInt(row[0]), true);
    view.setBigInt64(base + 8, BigInt(s.ptr), true);
    view.setBigInt64(base + 16, BigInt(s.len), true);
  });
  return { ptr, len: rows.length };
}

function readRecRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 24;
    const view = new DataView(e.memory.buffer);
    const id = Number(view.getBigInt64(base, true));
    const ptr = Number(view.getBigInt64(base + 8, true));
    const len = Number(view.getBigInt64(base + 16, true));
    const text = len === 0 ? "" : decoder.decode(new Uint8Array(e.memory.buffer, ptr, len));
    rows.push({ id, ptr, len, text });
  }
  return rows;
}

function freeRecRows(rows) {
  for (const row of rows) freeRec(row);
}

function readCOptRec(out) {
  const view = new DataView(e.memory.buffer);
  const tag = Number(view.getBigInt64(out, true));
  if (tag !== 0) {
    return { tag: 1, id: 0, ptr: 0, len: 0, text: "" };
  }
  const id = Number(view.getBigInt64(out + 8, true));
  const ptr = Number(view.getBigInt64(out + 16, true));
  const len = Number(view.getBigInt64(out + 24, true));
  const text = len === 0 ? "" : decoder.decode(new Uint8Array(e.memory.buffer, ptr, len));
  return { tag: 0, id, ptr, len, text };
}

function showOptRec(row) {
  return row.tag === 0 ? `some:${row.id}:${row.text}` : "none";
}

function freeOptRec(row) {
  if (row.tag === 0 && row.ptr) e.octo_free(row.ptr);
}

function readCResultRec(out) {
  const view = new DataView(e.memory.buffer);
  const tag = Number(view.getBigInt64(out, true));
  const id = Number(view.getBigInt64(out + 8, true));
  const ptr = Number(view.getBigInt64(out + 16, true));
  const len = Number(view.getBigInt64(out + 24, true));
  const text = len === 0 ? "" : decoder.decode(new Uint8Array(e.memory.buffer, ptr, len));
  return { tag: tag === 0 ? 0 : 1, id, ptr, len, text };
}

function showResRec(row) {
  return `${row.tag === 0 ? "ok" : "err"}:${row.id}:${row.text}`;
}

function freeResRec(row) {
  if (row.ptr) e.octo_free(row.ptr);
}

function allocOptRecRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 32));
  rows.forEach((row, index) => {
    const base = ptr + index * 32;
    const view = new DataView(e.memory.buffer);
    view.setBigInt64(base, BigInt(row[0]), true);
    if (row[0] === 0) {
      const s = allocString(row[2]);
      view.setBigInt64(base + 8, BigInt(row[1]), true);
      view.setBigInt64(base + 16, BigInt(s.ptr), true);
      view.setBigInt64(base + 24, BigInt(s.len), true);
    }
  });
  return { ptr, len: rows.length };
}

function allocResRecRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 32));
  rows.forEach((row, index) => {
    const base = ptr + index * 32;
    const view = new DataView(e.memory.buffer);
    const s = allocString(row[2]);
    view.setBigInt64(base, BigInt(row[0]), true);
    view.setBigInt64(base + 8, BigInt(row[1]), true);
    view.setBigInt64(base + 16, BigInt(s.ptr), true);
    view.setBigInt64(base + 24, BigInt(s.len), true);
  });
  return { ptr, len: rows.length };
}

function readOptRecRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(readCOptRec(list.ptr + index * 32));
  }
  return rows;
}

function freeOptRecRows(rows) {
  for (const row of rows) freeOptRec(row);
}

function readResRecRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(readCResultRec(list.ptr + index * 32));
  }
  return rows;
}

function freeResRecRows(rows) {
  for (const row of rows) freeResRec(row);
}

function freeStrList(list) {
  for (const entry of list.entries) {
    e.octo_free(entry.ptr);
  }
  e.octo_free(list.ptr);
}

function allocNestedInts(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 16));
  rows.forEach((row, index) => {
    const inner = allocInts(row);
    const view = new DataView(e.memory.buffer);
    view.setInt32(ptr + index * 16, inner.ptr, true);
    view.setBigInt64(ptr + index * 16 + 8, BigInt(inner.len), true);
  });
  return { ptr, len: rows.length };
}

function readNestedInts(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const view = new DataView(e.memory.buffer);
    const ptr = view.getInt32(list.ptr + index * 16, true);
    const len = Number(view.getBigInt64(list.ptr + index * 16 + 8, true));
    const values = [];
    for (let item = 0; item < len; item += 1) {
      values.push(view.getBigInt64(ptr + item * 8, true));
    }
    rows.push({ ptr, len, values });
  }
  return { ...list, rows };
}

function freeNestedInts(list) {
  for (const row of list.rows) {
    e.octo_free(row.ptr);
  }
  e.octo_free(list.ptr);
}

function allocNestedStrs(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 16));
  rows.forEach((row, index) => {
    const inner = allocStrList(row);
    const view = new DataView(e.memory.buffer);
    view.setInt32(ptr + index * 16, inner.ptr, true);
    view.setBigInt64(ptr + index * 16 + 8, BigInt(inner.len), true);
  });
  return { ptr, len: rows.length };
}

function readNestedStrs(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const view = new DataView(e.memory.buffer);
    const ptr = view.getInt32(list.ptr + index * 16, true);
    const len = Number(view.getBigInt64(list.ptr + index * 16 + 8, true));
    const entries = [];
    for (let item = 0; item < len; item += 1) {
      const entryPtr = view.getInt32(ptr + item * 16, true);
      const entryLen = Number(view.getBigInt64(ptr + item * 16 + 8, true));
      const text = decoder.decode(new Uint8Array(e.memory.buffer, entryPtr, entryLen));
      entries.push({ ptr: entryPtr, len: entryLen, text });
    }
    rows.push({ ptr, len, entries });
  }
  return { ...list, rows };
}

function freeNestedStrs(list) {
  for (const row of list.rows) {
    for (const entry of row.entries) {
      e.octo_free(entry.ptr);
    }
    e.octo_free(row.ptr);
  }
  e.octo_free(list.ptr);
}

function allocOptStrRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 24));
  rows.forEach((row, index) => {
    const base = ptr + index * 24;
    if (row === null) {
      dv().setBigInt64(base, 1n, true);
      dv().setInt32(base + 8, 0, true);
      dv().setBigInt64(base + 16, 0n, true);
    } else {
      const s = allocString(row);
      dv().setBigInt64(base, 0n, true);
      dv().setInt32(base + 8, s.ptr, true);
      dv().setBigInt64(base + 16, BigInt(s.len), true);
    }
  });
  return { ptr, len: rows.length };
}

function readOptStrRows(ptr, len) {
  const entries = [];
  for (let index = 0; index < len; index += 1) {
    const base = ptr + index * 24;
    const tag = Number(dv().getBigInt64(base, true));
    const sptr = dv().getInt32(base + 8, true);
    const slen = Number(dv().getBigInt64(base + 16, true));
    const text = tag === 0 ? decoder.decode(new Uint8Array(e.memory.buffer, sptr, slen)) : null;
    entries.push({ tag, ptr: sptr, len: slen, text });
  }
  return entries;
}

function freeOptStrRows(entries) {
  for (const entry of entries) {
    if (entry.ptr) e.octo_free(entry.ptr);
  }
}

function readOptStrList(out) {
  const list = readCList(out);
  const entries = readOptStrRows(list.ptr, list.len);
  e.octo_free(list.ptr);
  return entries;
}

function showOptStr(entries) {
  return entries.map((entry) => (entry.tag === 0 ? entry.text : "N")).join(",");
}

function allocNestedOptStrs(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 16));
  rows.forEach((row, index) => {
    const inner = allocOptStrRows(row);
    dv().setInt32(ptr + index * 16, inner.ptr, true);
    dv().setBigInt64(ptr + index * 16 + 8, BigInt(inner.len), true);
  });
  return { ptr, len: rows.length };
}

function readNestedOptStrs(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const ptr = dv().getInt32(list.ptr + index * 16, true);
    const len = Number(dv().getBigInt64(list.ptr + index * 16 + 8, true));
    const entries = readOptStrRows(ptr, len);
    if (ptr) e.octo_free(ptr);
    rows.push(entries);
  }
  e.octo_free(list.ptr);
  return rows;
}

function allocOptIntRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 24));
  rows.forEach((row, index) => {
    const base = ptr + index * 24;
    if (row === null) {
      dv().setBigInt64(base, 1n, true);
      dv().setInt32(base + 8, 0, true);
      dv().setBigInt64(base + 16, 0n, true);
    } else {
      const inner = allocInts(row);
      dv().setBigInt64(base, 0n, true);
      dv().setInt32(base + 8, inner.ptr, true);
      dv().setBigInt64(base + 16, BigInt(inner.len), true);
    }
  });
  return { ptr, len: rows.length };
}

function readOptIntRows(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 24;
    const tag = Number(dv().getBigInt64(base, true));
    const ptr = dv().getInt32(base + 8, true);
    const len = Number(dv().getBigInt64(base + 16, true));
    if (tag !== 0) {
      rows.push(null);
      continue;
    }
    const values = [];
    for (let item = 0; item < len; item += 1) {
      values.push(dv().getBigInt64(ptr + item * 8, true));
    }
    if (ptr) e.octo_free(ptr);
    rows.push(values);
  }
  e.octo_free(list.ptr);
  return rows;
}

function showOptInts(rows) {
  return rows
    .map((row) => (row === null ? "N" : `[${row.join(",")}]`))
    .join(";");
}

function allocOpt2Rows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 24));
  rows.forEach((row, index) => {
    const base = ptr + index * 24;
    dv().setBigInt64(base, BigInt(row[0]), true);
    dv().setBigInt64(base + 8, BigInt(row[1]), true);
    dv().setBigInt64(base + 16, BigInt(row[2]), true);
  });
  return { ptr, len: rows.length };
}

function readOpt2Rows(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 24;
    rows.push([
      dv().getBigInt64(base, true),
      dv().getBigInt64(base + 8, true),
      dv().getBigInt64(base + 16, true),
    ]);
  }
  e.octo_free(list.ptr);
  return rows;
}

function showOpt2Rows(rows) {
  return rows.map((row) => `[${row.join(",")}]`).join(";");
}

function allocOpt3Rows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 32));
  rows.forEach((row, index) => {
    const base = ptr + index * 32;
    dv().setBigInt64(base, BigInt(row[0]), true);
    dv().setBigInt64(base + 8, BigInt(row[1]), true);
    dv().setBigInt64(base + 16, BigInt(row[2]), true);
    dv().setBigInt64(base + 24, BigInt(row[3]), true);
  });
  return { ptr, len: rows.length };
}

function readOpt3Rows(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 32;
    rows.push([
      dv().getBigInt64(base, true),
      dv().getBigInt64(base + 8, true),
      dv().getBigInt64(base + 16, true),
      dv().getBigInt64(base + 24, true),
    ]);
  }
  e.octo_free(list.ptr);
  return rows;
}

function showOpt3Rows(rows) {
  return rows.map((row) => `[${row.join(",")}]`).join(";");
}

function allocOpt4Rows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 40));
  rows.forEach((row, index) => {
    const base = ptr + index * 40;
    dv().setBigInt64(base, BigInt(row[0]), true);
    dv().setBigInt64(base + 8, BigInt(row[1]), true);
    dv().setBigInt64(base + 16, BigInt(row[2]), true);
    dv().setBigInt64(base + 24, BigInt(row[3]), true);
    dv().setBigInt64(base + 32, BigInt(row[4]), true);
  });
  return { ptr, len: rows.length };
}

function readOpt4Rows(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 40;
    rows.push([
      dv().getBigInt64(base, true),
      dv().getBigInt64(base + 8, true),
      dv().getBigInt64(base + 16, true),
      dv().getBigInt64(base + 24, true),
      dv().getBigInt64(base + 32, true),
    ]);
  }
  e.octo_free(list.ptr);
  return rows;
}

function showOpt4Rows(rows) {
  return rows.map((row) => `[${row.join(",")}]`).join(";");
}

function allocOpt5Rows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 48));
  rows.forEach((row, index) => {
    const base = ptr + index * 48;
    for (let field = 0; field < 6; field += 1) {
      dv().setBigInt64(base + field * 8, BigInt(row[field]), true);
    }
  });
  return { ptr, len: rows.length };
}

function readOpt5Rows(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 48;
    const row = [];
    for (let field = 0; field < 6; field += 1) {
      row.push(dv().getBigInt64(base + field * 8, true));
    }
    rows.push(row);
  }
  e.octo_free(list.ptr);
  return rows;
}

function showOpt5Rows(rows) {
  return rows.map((row) => `[${row.join(",")}]`).join(";");
}

console.log(`wasm_add=${e.wasm_add(20n, 22n)}`);
console.log(`wasm_flag=${e.wasm_flag(1)}${e.wasm_flag(0)}`);

const input = allocString("octo");
const out = e.octo_alloc(16n);
e.wasm_greet(out, input.ptr, BigInt(input.len));
const greeting = readCStr(out);
check(greeting.text === "hello octo", `greet text ${greeting.text}`);
console.log(`wasm_greet=${greeting.text}`);
e.octo_free(greeting.ptr);
e.octo_free(input.ptr);
e.octo_free(out);

const litOut = e.octo_alloc(16n);
e.wasm_lit(litOut);
const literal = readCStr(litOut);
check(literal.text === "literal", `literal text ${literal.text}`);
console.log(`wasm_lit=${literal.text}`);
e.octo_free(literal.ptr);
e.octo_free(litOut);

const left = allocString("same");
const right = allocString("same");
const other = allocString("diff");
const equal = e.wasm_eq(left.ptr, BigInt(left.len), right.ptr, BigInt(right.len));
const unequal = e.wasm_eq(left.ptr, BigInt(left.len), other.ptr, BigInt(other.len));
check(equal === 1 && unequal === 0, `eq ${equal}/${unequal}`);
console.log(`wasm_eq=${equal}${unequal}`);
e.octo_free(left.ptr);
e.octo_free(right.ptr);
e.octo_free(other.ptr);

const beforeGrow = e.memory.buffer.byteLength;
const big = e.octo_alloc(1048576n);
const afterGrow = e.memory.buffer.byteLength;
check(afterGrow >= beforeGrow + 1048576, `memory did not grow: ${beforeGrow} -> ${afterGrow}`);
const bigBytes = new Uint8Array(e.memory.buffer, big, 1048576);
bigBytes[0] = 7;
bigBytes[1048575] = 9;
check(bigBytes[0] === 7 && bigBytes[1048575] === 9, "growth buffer not writable");
e.octo_free(big);
console.log(`wasm_grow=${afterGrow > beforeGrow}`);

// C ABI scalar lists (D036): ownership transfers into the caller/callee.
// The input buffers allocated below are freed by the octo export's drop;
// returned buffers and sret out slots are freed here with octo_free.
const ints = allocInts([20, 22]);
const sum = e.wasm_sum(ints.ptr, BigInt(ints.len));
check(sum === 42n, `list sum ${sum}`);
console.log(`wasm_sum=${sum}`);

const twiceOut = e.octo_alloc(16n);
const twiceInput = allocInts([2, 3]);
e.wasm_twice(twiceOut, twiceInput.ptr, BigInt(twiceInput.len));
const twice = readCList(twiceOut);
const twiceView = new DataView(e.memory.buffer);
const doubled = [
  twiceView.getBigInt64(twice.ptr, true),
  twiceView.getBigInt64(twice.ptr + 8, true),
];
check(doubled[0] === 4n && doubled[1] === 6n, `twice ${doubled}`);
console.log(`wasm_twice=${doubled.join(",")}`);
e.octo_free(twice.ptr);
e.octo_free(twiceOut);

const flags = allocBools([true, false, true]);
const trueCount = e.wasm_count_true(flags.ptr, BigInt(flags.len));
check(trueCount === 2n, `true count ${trueCount}`);
console.log(`wasm_count_true=${trueCount}`);

const invertOut = e.octo_alloc(16n);
const invertInput = allocBools([true, false]);
e.wasm_invert(invertOut, invertInput.ptr, BigInt(invertInput.len));
const inverted = readCList(invertOut);
const invertedBytes = Array.from(new Uint8Array(e.memory.buffer, inverted.ptr, inverted.len));
check(inverted.len === 2 && invertedBytes[0] === 0 && invertedBytes[1] === 1, `invert ${invertedBytes}`);
console.log(`wasm_invert=${invertedBytes.join(",")}`);
e.octo_free(inverted.ptr);
e.octo_free(invertOut);

const joinOut = e.octo_alloc(16n);
const joinInput = allocStrList(["red", "green", "blue"]);
e.wasm_join_strs(joinOut, joinInput.ptr, BigInt(joinInput.len));
const joined = readCStr(joinOut);
check(joined.text === "red|green|blue", `str join ${joined.text}`);
console.log(`wasm_join_strs=${joined.text}`);
e.octo_free(joined.ptr);
e.octo_free(joinOut);

const emptyJoinOut = e.octo_alloc(16n);
const emptyJoinInput = allocStrList([]);
e.wasm_join_strs(emptyJoinOut, emptyJoinInput.ptr, BigInt(emptyJoinInput.len));
const emptyJoined = readCStr(emptyJoinOut);
check(emptyJoined.text === "", `empty str join ${emptyJoined.text}`);
console.log(`wasm_join_empty=${emptyJoined.text === ""}`);
e.octo_free(emptyJoined.ptr);
e.octo_free(emptyJoinOut);

const echoOut = e.octo_alloc(16n);
const echoInput = allocStrList(["first", "second", ""]);
e.wasm_echo_strs(echoOut, echoInput.ptr, BigInt(echoInput.len));
const echoed = readStrList(echoOut);
check(
  echoed.len === 3 &&
    echoed.entries[0].text === "first" &&
    echoed.entries[1].text === "second" &&
    echoed.entries[2].text === "",
  `echo strs ${echoed.entries.map((entry) => entry.text)}`,
);
console.log(`wasm_echo_strs=${echoed.entries.map((entry) => entry.text).join(",")}`);
freeStrList(echoed);
e.octo_free(echoOut);

const makeOut = e.octo_alloc(16n);
const makeInput = allocString("x");
e.wasm_make_strs(makeOut, makeInput.ptr, BigInt(makeInput.len));
const made = readStrList(makeOut);
check(
  made.len === 2 && made.entries[0].text === "lit" && made.entries[1].text === "x!",
  `make strs ${made.entries.map((entry) => entry.text)}`,
);
console.log(`wasm_make_strs=${made.entries.map((entry) => entry.text).join(",")}`);
freeStrList(made);
e.octo_free(makeOut);
e.octo_free(makeInput.ptr);

const nestedInput = allocNestedInts([[1, 2], [], [3, 4, 5]]);
const nestedSum = e.wasm_nested_sum(nestedInput.ptr, BigInt(nestedInput.len));
check(nestedSum === 15n, `nested sum ${nestedSum}`);
console.log(`wasm_nested_sum=${nestedSum}`);

const emptyNested = allocNestedInts([]);
const emptySum = e.wasm_nested_sum(emptyNested.ptr, BigInt(emptyNested.len));
check(emptySum === 0n, `empty nested sum ${emptySum}`);
console.log(`wasm_nested_sum_empty=${emptySum}`);

const nestedMakeOut = e.octo_alloc(16n);
e.wasm_nested_make(nestedMakeOut);
const nestedMade = readNestedInts(nestedMakeOut);
check(
  nestedMade.rows.length === 2 &&
    nestedMade.rows[0].values.join(",") === "1,2" &&
    nestedMade.rows[1].values.join(",") === "3,4",
  `nested make ${nestedMade.rows.map((row) => row.values)}`,
);
console.log(
  `wasm_nested_make=${nestedMade.rows.map((row) => row.values.join(",")).join(";")}`,
);
freeNestedInts(nestedMade);
e.octo_free(nestedMakeOut);

const nestedStrOut = e.octo_alloc(16n);
e.wasm_nested_str_make(nestedStrOut);
const nestedStrs = readNestedStrs(nestedStrOut);
check(
  nestedStrs.rows.length === 2 &&
    nestedStrs.rows[0].entries.map((entry) => entry.text).join(",") === "a,b" &&
    nestedStrs.rows[1].entries.map((entry) => entry.text).join(",") === "c",
  `nested str make ${nestedStrs.rows.map((row) => row.entries.map((entry) => entry.text))}`,
);
console.log(
  `wasm_nested_str_make=${nestedStrs.rows
    .map((row) => row.entries.map((entry) => entry.text).join(","))
    .join(";")}`,
);
freeNestedStrs(nestedStrs);
e.octo_free(nestedStrOut);

const nestedJoinOut = e.octo_alloc(16n);
const nestedJoinInput = allocNestedStrs([["x", "y"], ["z"]]);
e.wasm_nested_str_join(nestedJoinOut, nestedJoinInput.ptr, BigInt(nestedJoinInput.len));
const nestedJoined = readCStr(nestedJoinOut);
check(nestedJoined.text === "xyz", `nested str join ${nestedJoined.text}`);
console.log(`wasm_nested_str_join=${nestedJoined.text}`);
e.octo_free(nestedJoined.ptr);
e.octo_free(nestedJoinOut);

const optIncOut = e.octo_alloc(16n);
e.wasm_opt_inc(optIncOut, 0n, 41n);
const optInc = readCOption(optIncOut);
check(optInc.tag === 0 && optInc.payload === 42, `opt inc ${optInc.tag}/${optInc.payload}`);
console.log(`wasm_opt_inc=${optInc.payload}`);
e.octo_free(optIncOut);

const optNoneOut = e.octo_alloc(16n);
e.wasm_opt_inc(optNoneOut, 1n, 0n);
const optNone = readCOption(optNoneOut);
check(optNone.tag === 1 && optNone.payload === 0, `opt none ${optNone.tag}/${optNone.payload}`);
console.log(`wasm_opt_none=${optNone.tag === 1}`);
e.octo_free(optNoneOut);

const optNotOut = e.octo_alloc(16n);
e.wasm_opt_not(optNotOut, 0n, 1n);
const optNot = readCOption(optNotOut);
check(optNot.tag === 0 && optNot.payload === 0, `opt not ${optNot.tag}/${optNot.payload}`);
console.log(`wasm_opt_not=${optNot.payload !== 0}`);
e.octo_free(optNotOut);

const optNotNoneOut = e.octo_alloc(16n);
e.wasm_opt_not(optNotNoneOut, 1n, 0n);
const optNotNone = readCOption(optNotNoneOut);
check(optNotNone.tag === 1, `opt not none ${optNotNone.tag}`);
console.log(`wasm_opt_not_none=${optNotNone.tag === 1}`);
e.octo_free(optNotNoneOut);

const optStrHello = allocString("hello");
const optStrLen = e.wasm_opt_str_len(0n, optStrHello.ptr, BigInt(optStrHello.len));
check(optStrLen === 5n, `opt str len ${optStrLen}`);
console.log(`wasm_opt_str_len=${optStrLen}`);

const optStrNoneLen = e.wasm_opt_str_len(1n, 0, 0n);
check(optStrNoneLen === -1n, `opt str none len ${optStrNoneLen}`);
console.log(`wasm_opt_str_len_none=${optStrNoneLen === -1n}`);

const optStrEmpty = allocString("");
const optStrEmptyLen = e.wasm_opt_str_len(0n, optStrEmpty.ptr, BigInt(optStrEmpty.len));
check(optStrEmptyLen === 0n, `opt str empty len ${optStrEmptyLen}`);
console.log(`wasm_opt_str_len_empty=${optStrEmptyLen === 0n}`);

const optStrWrapOut = e.octo_alloc(24n);
const optStrWrapInput = allocString("abc");
e.wasm_opt_str_wrap(optStrWrapOut, 0n, optStrWrapInput.ptr, BigInt(optStrWrapInput.len));
const optStrWrapped = readCOptionStr(optStrWrapOut);
check(
  optStrWrapped.tag === 0 && optStrWrapped.text === "[abc]",
  `opt str wrap ${optStrWrapped.tag}/${optStrWrapped.text}`,
);
console.log(`wasm_opt_str_wrap=${optStrWrapped.text}`);
e.octo_free(optStrWrapped.ptr);
e.octo_free(optStrWrapOut);

const optStrNoneOut = e.octo_alloc(24n);
e.wasm_opt_str_wrap(optStrNoneOut, 1n, 0, 0n);
const optStrNone = readCOptionStr(optStrNoneOut);
check(
  optStrNone.tag === 1 && optStrNone.ptr === 0 && optStrNone.len === 0,
  `opt str none ${optStrNone.tag}/${optStrNone.ptr}/${optStrNone.len}`,
);
console.log(`wasm_opt_str_wrap_none=${optStrNone.tag === 1}`);
e.octo_free(optStrNoneOut);

const optStrLitOut = e.octo_alloc(24n);
e.wasm_opt_str_lit(optStrLitOut);
const optStrLit = readCOptionStr(optStrLitOut);
check(
  optStrLit.tag === 0 && optStrLit.text === "literal",
  `opt str lit ${optStrLit.tag}/${optStrLit.text}`,
);
console.log(`wasm_opt_str_lit=${optStrLit.text}`);
e.octo_free(optStrLit.ptr);
e.octo_free(optStrLitOut);

const optListInput = allocInts([1, 2, 3]);
const optListSum = e.wasm_opt_list_sum(0n, optListInput.ptr, BigInt(optListInput.len));
check(optListSum === 6n, `opt list sum ${optListSum}`);
console.log(`wasm_opt_list_sum=${optListSum}`);

const optListNoneSum = e.wasm_opt_list_sum(1n, 0, 0n);
check(optListNoneSum === -1n, `opt list none sum ${optListNoneSum}`);
console.log(`wasm_opt_list_sum_none=${optListNoneSum === -1n}`);

const optListEmpty = allocInts([]);
const optListEmptySum = e.wasm_opt_list_sum(0n, optListEmpty.ptr, BigInt(optListEmpty.len));
check(optListEmptySum === 0n, `opt list empty sum ${optListEmptySum}`);
console.log(`wasm_opt_list_sum_empty=${optListEmptySum === 0n}`);

const optListMakeOut = e.octo_alloc(24n);
e.wasm_opt_list_make(optListMakeOut);
const optListMade = readCOptionList(optListMakeOut);
const optListMadeValues = [0, 1].map((index) =>
  new DataView(e.memory.buffer).getBigInt64(optListMade.ptr + index * 8, true),
);
check(
  optListMade.tag === 0 && optListMade.len === 2 &&
    optListMadeValues.join(",") === "1,2",
  `opt list make ${optListMade.tag}/${optListMade.len}/${optListMadeValues}`,
);
console.log(`wasm_opt_list_make=${optListMadeValues.join(",")}`);
e.octo_free(optListMade.ptr);
e.octo_free(optListMakeOut);

const optListNoneOut = e.octo_alloc(24n);
e.wasm_opt_list_none(optListNoneOut);
const optListNone = readCOptionList(optListNoneOut);
check(
  optListNone.tag === 1 && optListNone.ptr === 0 && optListNone.len === 0,
  `opt list none ${optListNone.tag}/${optListNone.ptr}/${optListNone.len}`,
);
console.log(`wasm_opt_list_none=${optListNone.tag === 1}`);
e.octo_free(optListNoneOut);

const optStrListInput = allocStrList(["a", "bb"]);
const optStrListLen = e.wasm_opt_str_list_len(
  0n,
  optStrListInput.ptr,
  BigInt(optStrListInput.len),
);
check(optStrListLen === 2n, `opt str list len ${optStrListLen}`);
console.log(`wasm_opt_str_list_len=${optStrListLen}`);

const optStrListNoneLen = e.wasm_opt_str_list_len(1n, 0, 0n);
check(optStrListNoneLen === -1n, `opt str list none len ${optStrListNoneLen}`);
console.log(`wasm_opt_str_list_len_none=${optStrListNoneLen === -1n}`);

const resIncOut = e.octo_alloc(16n);
e.wasm_result_inc(resIncOut, 0n, 41n);
const resInc = readCOption(resIncOut);
check(resInc.tag === 0 && resInc.payload === 42, `result inc ${resInc.tag}/${resInc.payload}`);
console.log(`wasm_result_inc=${resInc.payload}`);
e.octo_free(resIncOut);

const resIncErrOut = e.octo_alloc(16n);
e.wasm_result_inc(resIncErrOut, 1n, 7n);
const resIncErr = readCOption(resIncErrOut);
check(
  resIncErr.tag === 1 && resIncErr.payload === 7,
  `result inc err ${resIncErr.tag}/${resIncErr.payload}`,
);
console.log(`wasm_result_inc_err=${resIncErr.tag === 1 && resIncErr.payload === 7}`);
e.octo_free(resIncErrOut);

const resMixedOkOut = e.octo_alloc(16n);
e.wasm_result_mixed(resMixedOkOut, 0n, 21n);
const resMixedOk = readCOption(resMixedOkOut);
check(
  resMixedOk.tag === 0 && resMixedOk.payload === 42,
  `result mixed ok ${resMixedOk.tag}/${resMixedOk.payload}`,
);
console.log(`wasm_result_mixed_ok=${resMixedOk.payload}`);
e.octo_free(resMixedOkOut);

const resMixedErrOut = e.octo_alloc(16n);
e.wasm_result_mixed(resMixedErrOut, 1n, 1n);
const resMixedErr = readCOption(resMixedErrOut);
check(
  resMixedErr.tag === 1 && resMixedErr.payload === 0,
  `result mixed err ${resMixedErr.tag}/${resMixedErr.payload}`,
);
console.log(`wasm_result_mixed_err=${resMixedErr.tag === 1 && resMixedErr.payload === 0}`);
e.octo_free(resMixedErrOut);

const resBoolOkOut = e.octo_alloc(16n);
e.wasm_result_bool(resBoolOkOut, 0n, 1n);
const resBoolOk = readCOption(resBoolOkOut);
check(
  resBoolOk.tag === 0 && resBoolOk.payload === 0,
  `result bool ok ${resBoolOk.tag}/${resBoolOk.payload}`,
);
console.log(`wasm_result_bool_ok=${resBoolOk.tag === 0 && resBoolOk.payload === 0}`);
e.octo_free(resBoolOkOut);

const resBoolErrOut = e.octo_alloc(16n);
e.wasm_result_bool(resBoolErrOut, 1n, 1n);
const resBoolErr = readCOption(resBoolErrOut);
check(
  resBoolErr.tag === 1 && resBoolErr.payload === 1,
  `result bool err ${resBoolErr.tag}/${resBoolErr.payload}`,
);
console.log(`wasm_result_bool_err=${resBoolErr.tag === 1 && resBoolErr.payload === 1}`);
e.octo_free(resBoolErrOut);

const resStrHello = allocString("hello");
const resStrLenOk = e.wasm_resstr_len(0n, resStrHello.ptr, BigInt(resStrHello.len));
check(resStrLenOk === 5n, `resstr len ok ${resStrLenOk}`);
console.log(`wasm_resstr_len_ok=${resStrLenOk}`);

const resStrBad = allocString("bad");
const resStrLenErr = e.wasm_resstr_len(1n, resStrBad.ptr, BigInt(resStrBad.len));
check(resStrLenErr === 3n, `resstr len err ${resStrLenErr}`);
console.log(`wasm_resstr_len_err=${resStrLenErr}`);

const resStrWrapOut = e.octo_alloc(24n);
const resStrWrapInput = allocString("abc");
e.wasm_resstr_wrap(resStrWrapOut, 0n, resStrWrapInput.ptr, BigInt(resStrWrapInput.len));
const resStrWrappedOk = readCResultStr(resStrWrapOut);
check(
  resStrWrappedOk.tag === 0 && resStrWrappedOk.text === "<abc>",
  `resstr wrap ok ${resStrWrappedOk.tag}/${resStrWrappedOk.text}`,
);
console.log(`wasm_resstr_wrap_ok=${resStrWrappedOk.text}`);
e.octo_free(resStrWrappedOk.ptr);
e.octo_free(resStrWrapOut);

const resStrWrapErrOut = e.octo_alloc(24n);
const resStrWrapErrInput = allocString("e");
e.wasm_resstr_wrap(
  resStrWrapErrOut,
  1n,
  resStrWrapErrInput.ptr,
  BigInt(resStrWrapErrInput.len),
);
const resStrWrappedErr = readCResultStr(resStrWrapErrOut);
check(
  resStrWrappedErr.tag === 1 && resStrWrappedErr.text === "[e]",
  `resstr wrap err ${resStrWrappedErr.tag}/${resStrWrappedErr.text}`,
);
console.log(`wasm_resstr_wrap_err=${resStrWrappedErr.text}`);
e.octo_free(resStrWrappedErr.ptr);
e.octo_free(resStrWrapErrOut);

const resStrWrapEmptyOut = e.octo_alloc(24n);
const resStrWrapEmptyInput = allocString("");
e.wasm_resstr_wrap(
  resStrWrapEmptyOut,
  0n,
  resStrWrapEmptyInput.ptr,
  BigInt(resStrWrapEmptyInput.len),
);
const resStrWrappedEmpty = readCResultStr(resStrWrapEmptyOut);
check(
  resStrWrappedEmpty.tag === 0 && resStrWrappedEmpty.text === "<>",
  `resstr wrap empty ${resStrWrappedEmpty.tag}/${resStrWrappedEmpty.text}`,
);
console.log(`wasm_resstr_wrap_empty=${resStrWrappedEmpty.text}`);
e.octo_free(resStrWrappedEmpty.ptr);
e.octo_free(resStrWrapEmptyOut);

const resStrFlipOkOut = e.octo_alloc(24n);
const resStrFlipOkInput = allocString("s");
e.wasm_resstr_flip(resStrFlipOkOut, 0n, resStrFlipOkInput.ptr, BigInt(resStrFlipOkInput.len));
const resStrFlippedOk = readCResultStr(resStrFlipOkOut);
check(
  resStrFlippedOk.tag === 1 && resStrFlippedOk.text === "s",
  `resstr flip ok ${resStrFlippedOk.tag}/${resStrFlippedOk.text}`,
);
console.log(
  `wasm_resstr_flip_ok=${resStrFlippedOk.tag === 1 && resStrFlippedOk.text === "s"}`,
);
e.octo_free(resStrFlippedOk.ptr);
e.octo_free(resStrFlipOkOut);

const resStrFlipErrOut = e.octo_alloc(24n);
const resStrFlipErrInput = allocString("e");
e.wasm_resstr_flip(
  resStrFlipErrOut,
  1n,
  resStrFlipErrInput.ptr,
  BigInt(resStrFlipErrInput.len),
);
const resStrFlippedErr = readCResultStr(resStrFlipErrOut);
check(
  resStrFlippedErr.tag === 0 && resStrFlippedErr.text === "e",
  `resstr flip err ${resStrFlippedErr.tag}/${resStrFlippedErr.text}`,
);
console.log(
  `wasm_resstr_flip_err=${resStrFlippedErr.tag === 0 && resStrFlippedErr.text === "e"}`,
);
e.octo_free(resStrFlippedErr.ptr);
e.octo_free(resStrFlipErrOut);

// C ABI affine enum lists and Option[List] list elements (D323-D326).
const optStrsLenInput = allocOptStrRows(["ab", null]);
const optStrsLen = e.wasm_opt_strs_len(optStrsLenInput.ptr, BigInt(optStrsLenInput.len));
check(optStrsLen === 2n, `opt strs len ${optStrsLen}`);
console.log(`wasm_opt_strs_len=${optStrsLen}`);

const optStrsEchoOut = e.octo_alloc(16n);
const optStrsEchoInput = allocOptStrRows(["x", null, ""]);
e.wasm_opt_strs_echo(optStrsEchoOut, optStrsEchoInput.ptr, BigInt(optStrsEchoInput.len));
const optStrsEcho = readOptStrList(optStrsEchoOut);
check(
  showOptStr(optStrsEcho) === "x,N,",
  `opt strs echo ${showOptStr(optStrsEcho)}`,
);
console.log(`wasm_opt_strs_echo=${showOptStr(optStrsEcho)}`);
freeOptStrRows(optStrsEcho);
e.octo_free(optStrsEchoOut);

const optStrsMakeOut = e.octo_alloc(16n);
e.wasm_opt_strs_make(optStrsMakeOut);
const optStrsMade = readOptStrList(optStrsMakeOut);
check(
  showOptStr(optStrsMade) === "ab,N,",
  `opt strs make ${showOptStr(optStrsMade)}`,
);
console.log(`wasm_opt_strs_make=${showOptStr(optStrsMade)}`);
freeOptStrRows(optStrsMade);
e.octo_free(optStrsMakeOut);

const nestedOptsLenInput = allocNestedOptStrs([["a", "bb"], []]);
const nestedOptsLen = e.wasm_nested_opt_strs_len(
  nestedOptsLenInput.ptr,
  BigInt(nestedOptsLenInput.len),
);
check(nestedOptsLen === 3n, `nested opt strs len ${nestedOptsLen}`);
console.log(`wasm_nested_opt_strs_len=${nestedOptsLen}`);

const nestedOptsEchoOut = e.octo_alloc(16n);
const nestedOptsEchoInput = allocNestedOptStrs([["x", null], [""]]);
e.wasm_nested_opt_strs_echo(
  nestedOptsEchoOut,
  nestedOptsEchoInput.ptr,
  BigInt(nestedOptsEchoInput.len),
);
const nestedOptsEcho = readNestedOptStrs(nestedOptsEchoOut);
const nestedOptsText = nestedOptsEcho
  .map((row) => `[${showOptStr(row)}]`)
  .join(";");
check(nestedOptsText === "[x,N];[]", `nested opt strs echo ${nestedOptsText}`);
console.log(`wasm_nested_opt_strs_echo=${nestedOptsText}`);
for (const row of nestedOptsEcho) freeOptStrRows(row);
e.octo_free(nestedOptsEchoOut);

const optDeepInput = allocNestedOptStrs([["a", "bc"], []]);
const optDeepLen = e.wasm_opt_deep_len(0n, optDeepInput.ptr, BigInt(optDeepInput.len));
check(optDeepLen === 3n, `opt deep len ${optDeepLen}`);
console.log(`wasm_opt_deep_len=${optDeepLen}`);
const optDeepNone = e.wasm_opt_deep_len(1n, 0, 0n);
check(optDeepNone === -1n, `opt deep none ${optDeepNone}`);
console.log(`wasm_opt_deep_none=${optDeepNone === -1n}`);

const optRowsLenInput = allocOptIntRows([[1, 2], null, [3]]);
const optRowsLen = e.wasm_opt_rows_len(optRowsLenInput.ptr, BigInt(optRowsLenInput.len));
check(optRowsLen === 3n, `opt rows len ${optRowsLen}`);
console.log(`wasm_opt_rows_len=${optRowsLen}`);

const optRowsEchoOut = e.octo_alloc(16n);
const optRowsEchoInput = allocOptIntRows([[4], null, [5, 6]]);
e.wasm_opt_rows_echo(
  optRowsEchoOut,
  optRowsEchoInput.ptr,
  BigInt(optRowsEchoInput.len),
);
const optRowsEcho = readOptIntRows(optRowsEchoOut);
check(showOptInts(optRowsEcho) === "[4];N;[5,6]", `opt rows echo ${showOptInts(optRowsEcho)}`);
console.log(`wasm_opt_rows_echo=${showOptInts(optRowsEcho)}`);
e.octo_free(optRowsEchoOut);

const optRowsMakeOut = e.octo_alloc(16n);
e.wasm_opt_rows_make(optRowsMakeOut);
const optRowsMade = readOptIntRows(optRowsMakeOut);
check(showOptInts(optRowsMade) === "[7,8];N", `opt rows make ${showOptInts(optRowsMade)}`);
console.log(`wasm_opt_rows_make=${showOptInts(optRowsMade)}`);
e.octo_free(optRowsMakeOut);

// Direct C ABI nested scalar options (D327): 24-byte {outer tag, inner tag, payload}.
const opt2EchoOut = e.octo_alloc(24n);
e.wasm_opt2_echo(opt2EchoOut, 0n, 0n, 55n);
const opt2Echo = [0, 8, 16].map((offset) =>
  Number(dv().getBigInt64(Number(opt2EchoOut) + offset, true)),
);
check(opt2Echo.join(",") === "0,0,55", `opt2 echo ${opt2Echo}`);
console.log(`wasm_opt2_echo=${opt2Echo.join(",")}`);
e.octo_free(opt2EchoOut);

const opt2NoneOut = e.octo_alloc(24n);
e.wasm_opt2_echo(opt2NoneOut, 3n, 9n, 11n);
const opt2None = [0, 8, 16].map((offset) =>
  Number(dv().getBigInt64(Number(opt2NoneOut) + offset, true)),
);
check(opt2None.join(",") === "1,0,0", `opt2 none ${opt2None}`);
console.log(`wasm_opt2_echo_norm=${opt2None.join(",")}`);
e.octo_free(opt2NoneOut);

const opt2FlagOut = e.octo_alloc(24n);
e.wasm_opt2_flag(opt2FlagOut, 0n, 0n, 5n);
const opt2Flag = [0, 8, 16].map((offset) =>
  Number(dv().getBigInt64(Number(opt2FlagOut) + offset, true)),
);
check(opt2Flag.join(",") === "0,0,1", `opt2 flag ${opt2Flag}`);
console.log(`wasm_opt2_flag=${opt2Flag.join(",")}`);
e.octo_free(opt2FlagOut);

const opt2FlagNoneOut = e.octo_alloc(24n);
e.wasm_opt2_flag(opt2FlagNoneOut, 0n, 1n, 1n);
const opt2FlagNone = [0, 8, 16].map((offset) =>
  Number(dv().getBigInt64(Number(opt2FlagNoneOut) + offset, true)),
);
check(opt2FlagNone.join(",") === "0,1,0", `opt2 flag none ${opt2FlagNone}`);
console.log(`wasm_opt2_flag_norm=${opt2FlagNone.join(",")}`);
e.octo_free(opt2FlagNoneOut);

const opt2Made = [0n, 1n, 2n].map((kind) => {
  const out = e.octo_alloc(24n);
  e.wasm_opt2_make(out, kind, 77n);
  const values = [0, 8, 16].map((offset) =>
    Number(dv().getBigInt64(Number(out) + offset, true)),
  );
  e.octo_free(out);
  return `[${values.join(",")}]`;
});
check(
  opt2Made.join(";") === "[1,0,0];[0,1,0];[0,0,77]",
  `opt2 make ${opt2Made.join(";")}`,
);
console.log(`wasm_opt2_make=${opt2Made.join(";")}`);

// C ABI lists of nested scalar options (D328): 24-byte rows.
const opt2RowsEchoOut = e.octo_alloc(16n);
const opt2RowsEchoInput = allocOpt2Rows([
  [0, 0, 4],
  [0, 3, 7],
  [2, 9, 11],
  [0, 0, 0],
]);
e.wasm_opt2_rows_echo(
  opt2RowsEchoOut,
  opt2RowsEchoInput.ptr,
  BigInt(opt2RowsEchoInput.len),
);
const opt2RowsEcho = readOpt2Rows(opt2RowsEchoOut);
check(
  showOpt2Rows(opt2RowsEcho) === "[0,0,4];[0,1,0];[1,0,0];[0,0,0]",
  `opt2 rows echo ${showOpt2Rows(opt2RowsEcho)}`,
);
console.log(`wasm_opt2_rows_echo=${showOpt2Rows(opt2RowsEcho)}`);
e.octo_free(opt2RowsEchoOut);

const opt2FlagsEchoOut = e.octo_alloc(16n);
const opt2FlagsEchoInput = allocOpt2Rows([
  [0, 0, 5],
  [0, 2, 7],
  [4, 9, 1],
]);
e.wasm_opt2_flags_echo(
  opt2FlagsEchoOut,
  opt2FlagsEchoInput.ptr,
  BigInt(opt2FlagsEchoInput.len),
);
const opt2FlagsEcho = readOpt2Rows(opt2FlagsEchoOut);
check(
  showOpt2Rows(opt2FlagsEcho) === "[0,0,1];[0,1,0];[1,0,0]",
  `opt2 flags echo ${showOpt2Rows(opt2FlagsEcho)}`,
);
console.log(`wasm_opt2_flags_echo=${showOpt2Rows(opt2FlagsEcho)}`);
e.octo_free(opt2FlagsEchoOut);

const opt2RowsMakeOut = e.octo_alloc(16n);
e.wasm_opt2_rows_make(opt2RowsMakeOut);
const opt2RowsMade = readOpt2Rows(opt2RowsMakeOut);
check(
  showOpt2Rows(opt2RowsMade) === "[0,0,7];[0,1,0];[1,0,0]",
  `opt2 rows make ${showOpt2Rows(opt2RowsMade)}`,
);
console.log(`wasm_opt2_rows_make=${showOpt2Rows(opt2RowsMade)}`);
e.octo_free(opt2RowsMakeOut);

// Direct C ABI triple-nested scalar options (D363): 32-byte {tag, tag, tag, payload}.
const opt3EchoOut = e.octo_alloc(32n);
e.wasm_opt3_echo(opt3EchoOut, 0n, 0n, 0n, 55n);
const opt3Echo = [0, 8, 16, 24].map((offset) =>
  Number(dv().getBigInt64(Number(opt3EchoOut) + offset, true)),
);
check(opt3Echo.join(",") === "0,0,0,55", `opt3 echo ${opt3Echo}`);
console.log(`wasm_opt3_echo=${opt3Echo.join(",")}`);
e.octo_free(opt3EchoOut);

const opt3NoneOut = e.octo_alloc(32n);
e.wasm_opt3_echo(opt3NoneOut, 3n, 9n, 11n, 13n);
const opt3None = [0, 8, 16, 24].map((offset) =>
  Number(dv().getBigInt64(Number(opt3NoneOut) + offset, true)),
);
check(opt3None.join(",") === "1,0,0,0", `opt3 none ${opt3None}`);
console.log(`wasm_opt3_echo_norm=${opt3None.join(",")}`);
e.octo_free(opt3NoneOut);

const opt3FlagOut = e.octo_alloc(32n);
e.wasm_opt3_flag(opt3FlagOut, 0n, 0n, 0n, 5n);
const opt3Flag = [0, 8, 16, 24].map((offset) =>
  Number(dv().getBigInt64(Number(opt3FlagOut) + offset, true)),
);
check(opt3Flag.join(",") === "0,0,0,1", `opt3 flag ${opt3Flag}`);
console.log(`wasm_opt3_flag=${opt3Flag.join(",")}`);
e.octo_free(opt3FlagOut);

const opt3FlagInnerNoneOut = e.octo_alloc(32n);
e.wasm_opt3_flag(opt3FlagInnerNoneOut, 0n, 0n, 1n, 1n);
const opt3FlagInnerNone = [0, 8, 16, 24].map((offset) =>
  Number(dv().getBigInt64(Number(opt3FlagInnerNoneOut) + offset, true)),
);
check(
  opt3FlagInnerNone.join(",") === "0,0,1,0",
  `opt3 flag inner none ${opt3FlagInnerNone}`,
);
console.log(`wasm_opt3_flag_norm=${opt3FlagInnerNone.join(",")}`);
e.octo_free(opt3FlagInnerNoneOut);

const opt3Made = [0n, 1n, 2n, 3n].map((kind) => {
  const out = e.octo_alloc(32n);
  e.wasm_opt3_make(out, kind, 77n);
  const values = [0, 8, 16, 24].map((offset) =>
    Number(dv().getBigInt64(Number(out) + offset, true)),
  );
  e.octo_free(out);
  return `[${values.join(",")}]`;
});
check(
  opt3Made.join(";") === "[1,0,0,0];[0,1,0,0];[0,0,1,0];[0,0,0,77]",
  `opt3 make ${opt3Made.join(";")}`,
);
console.log(`wasm_opt3_make=${opt3Made.join(";")}`);

// C ABI lists of triple-nested scalar options (D363): 32-byte rows.
const opt3RowsEchoOut = e.octo_alloc(16n);
const opt3RowsEchoInput = allocOpt3Rows([
  [0, 0, 0, 4],
  [0, 0, 3, 7],
  [0, 2, 9, 11],
  [0, 0, 1, 5],
  [2, 9, 11, 13],
  [0, 0, 0, 0],
]);
e.wasm_opt3_rows_echo(
  opt3RowsEchoOut,
  opt3RowsEchoInput.ptr,
  BigInt(opt3RowsEchoInput.len),
);
const opt3RowsEcho = readOpt3Rows(opt3RowsEchoOut);
check(
  showOpt3Rows(opt3RowsEcho) ===
    "[0,0,0,4];[0,0,1,0];[0,1,0,0];[0,0,1,0];[1,0,0,0];[0,0,0,0]",
  `opt3 rows echo ${showOpt3Rows(opt3RowsEcho)}`,
);
console.log(`wasm_opt3_rows_echo=${showOpt3Rows(opt3RowsEcho)}`);
e.octo_free(opt3RowsEchoOut);

const opt3FlagsEchoOut = e.octo_alloc(16n);
const opt3FlagsEchoInput = allocOpt3Rows([
  [0, 0, 0, 5],
  [0, 0, 2, 7],
  [0, 1, 5, 1],
  [4, 9, 1, 1],
]);
e.wasm_opt3_flags_echo(
  opt3FlagsEchoOut,
  opt3FlagsEchoInput.ptr,
  BigInt(opt3FlagsEchoInput.len),
);
const opt3FlagsEcho = readOpt3Rows(opt3FlagsEchoOut);
check(
  showOpt3Rows(opt3FlagsEcho) ===
    "[0,0,0,1];[0,0,1,0];[0,1,0,0];[1,0,0,0]",
  `opt3 flags echo ${showOpt3Rows(opt3FlagsEcho)}`,
);
console.log(`wasm_opt3_flags_echo=${showOpt3Rows(opt3FlagsEcho)}`);
e.octo_free(opt3FlagsEchoOut);

const opt3RowsMakeOut = e.octo_alloc(16n);
e.wasm_opt3_rows_make(opt3RowsMakeOut);
const opt3RowsMade = readOpt3Rows(opt3RowsMakeOut);
check(
  showOpt3Rows(opt3RowsMade) === "[0,0,0,7];[0,0,1,0];[0,1,0,0];[1,0,0,0]",
  `opt3 rows make ${showOpt3Rows(opt3RowsMade)}`,
);
console.log(`wasm_opt3_rows_make=${showOpt3Rows(opt3RowsMade)}`);
e.octo_free(opt3RowsMakeOut);

// Direct C ABI depth-four nested scalar options (D364): 40-byte rows.
const opt4EchoOut = e.octo_alloc(40n);
e.wasm_opt4_echo(opt4EchoOut, 0n, 0n, 0n, 0n, 55n);
const opt4Echo = [0, 8, 16, 24, 32].map((offset) =>
  Number(dv().getBigInt64(Number(opt4EchoOut) + offset, true)),
);
check(opt4Echo.join(",") === "0,0,0,0,55", `opt4 echo ${opt4Echo}`);
console.log(`wasm_opt4_echo=${opt4Echo.join(",")}`);
e.octo_free(opt4EchoOut);

const opt4NoneOut = e.octo_alloc(40n);
e.wasm_opt4_echo(opt4NoneOut, 3n, 9n, 11n, 13n, 15n);
const opt4None = [0, 8, 16, 24, 32].map((offset) =>
  Number(dv().getBigInt64(Number(opt4NoneOut) + offset, true)),
);
check(opt4None.join(",") === "1,0,0,0,0", `opt4 none ${opt4None}`);
console.log(`wasm_opt4_echo_norm=${opt4None.join(",")}`);
e.octo_free(opt4NoneOut);

const opt4FlagOut = e.octo_alloc(40n);
e.wasm_opt4_flag(opt4FlagOut, 0n, 0n, 0n, 0n, 5n);
const opt4Flag = [0, 8, 16, 24, 32].map((offset) =>
  Number(dv().getBigInt64(Number(opt4FlagOut) + offset, true)),
);
check(opt4Flag.join(",") === "0,0,0,0,1", `opt4 flag ${opt4Flag}`);
console.log(`wasm_opt4_flag=${opt4Flag.join(",")}`);
e.octo_free(opt4FlagOut);

const opt4FlagInnerNoneOut = e.octo_alloc(40n);
e.wasm_opt4_flag(opt4FlagInnerNoneOut, 0n, 0n, 0n, 1n, 1n);
const opt4FlagInnerNone = [0, 8, 16, 24, 32].map((offset) =>
  Number(dv().getBigInt64(Number(opt4FlagInnerNoneOut) + offset, true)),
);
check(
  opt4FlagInnerNone.join(",") === "0,0,0,1,0",
  `opt4 flag inner none ${opt4FlagInnerNone}`,
);
console.log(`wasm_opt4_flag_norm=${opt4FlagInnerNone.join(",")}`);
e.octo_free(opt4FlagInnerNoneOut);

const opt4Made = [0n, 1n, 2n, 3n, 4n].map((kind) => {
  const out = e.octo_alloc(40n);
  e.wasm_opt4_make(out, kind, 77n);
  const values = [0, 8, 16, 24, 32].map((offset) =>
    Number(dv().getBigInt64(Number(out) + offset, true)),
  );
  e.octo_free(out);
  return `[${values.join(",")}]`;
});
check(
  opt4Made.join(";") ===
    "[1,0,0,0,0];[0,1,0,0,0];[0,0,1,0,0];[0,0,0,1,0];[0,0,0,0,77]",
  `opt4 make ${opt4Made.join(";")}`,
);
console.log(`wasm_opt4_make=${opt4Made.join(";")}`);

// C ABI lists of depth-four nested scalar options (D364): 40-byte rows.
const opt4RowsEchoOut = e.octo_alloc(16n);
const opt4RowsEchoInput = allocOpt4Rows([
  [0, 0, 0, 0, 4],
  [0, 0, 0, 3, 7],
  [0, 0, 2, 9, 11],
  [0, 0, 0, 1, 5],
  [2, 9, 11, 13, 15],
  [0, 0, 0, 0, 0],
]);
e.wasm_opt4_rows_echo(
  opt4RowsEchoOut,
  opt4RowsEchoInput.ptr,
  BigInt(opt4RowsEchoInput.len),
);
const opt4RowsEcho = readOpt4Rows(opt4RowsEchoOut);
check(
  showOpt4Rows(opt4RowsEcho) ===
    "[0,0,0,0,4];[0,0,0,1,0];[0,0,1,0,0];[0,0,0,1,0];[1,0,0,0,0];[0,0,0,0,0]",
  `opt4 rows echo ${showOpt4Rows(opt4RowsEcho)}`,
);
console.log(`wasm_opt4_rows_echo=${showOpt4Rows(opt4RowsEcho)}`);
e.octo_free(opt4RowsEchoOut);

const opt4FlagsEchoOut = e.octo_alloc(16n);
const opt4FlagsEchoInput = allocOpt4Rows([
  [0, 0, 0, 0, 5],
  [0, 0, 0, 2, 7],
  [0, 0, 1, 5, 1],
  [0, 3, 9, 11, 13],
  [4, 9, 1, 1, 1],
]);
e.wasm_opt4_flags_echo(
  opt4FlagsEchoOut,
  opt4FlagsEchoInput.ptr,
  BigInt(opt4FlagsEchoInput.len),
);
const opt4FlagsEcho = readOpt4Rows(opt4FlagsEchoOut);
check(
  showOpt4Rows(opt4FlagsEcho) ===
    "[0,0,0,0,1];[0,0,0,1,0];[0,0,1,0,0];[0,1,0,0,0];[1,0,0,0,0]",
  `opt4 flags echo ${showOpt4Rows(opt4FlagsEcho)}`,
);
console.log(`wasm_opt4_flags_echo=${showOpt4Rows(opt4FlagsEcho)}`);
e.octo_free(opt4FlagsEchoOut);

const opt4RowsMakeOut = e.octo_alloc(16n);
e.wasm_opt4_rows_make(opt4RowsMakeOut);
const opt4RowsMade = readOpt4Rows(opt4RowsMakeOut);
check(
  showOpt4Rows(opt4RowsMade) ===
    "[0,0,0,0,7];[0,0,0,1,0];[0,1,0,0,0];[1,0,0,0,0]",
  `opt4 rows make ${showOpt4Rows(opt4RowsMade)}`,
);
console.log(`wasm_opt4_rows_make=${showOpt4Rows(opt4RowsMade)}`);
e.octo_free(opt4RowsMakeOut);

// Direct C ABI depth-five nested scalar options (D365): 48-byte rows.
const opt5EchoOut = e.octo_alloc(48n);
e.wasm_opt5_echo(opt5EchoOut, 0n, 0n, 0n, 0n, 0n, 55n);
const opt5Echo = [0, 8, 16, 24, 32, 40].map((offset) =>
  Number(dv().getBigInt64(Number(opt5EchoOut) + offset, true)),
);
check(
  opt5Echo.join(",") === "0,0,0,0,0,55",
  `opt5 echo ${opt5Echo}`,
);
console.log(`wasm_opt5_echo=${opt5Echo.join(",")}`);
e.octo_free(opt5EchoOut);

const opt5NoneOut = e.octo_alloc(48n);
e.wasm_opt5_echo(opt5NoneOut, 3n, 9n, 11n, 13n, 15n, 17n);
const opt5None = [0, 8, 16, 24, 32, 40].map((offset) =>
  Number(dv().getBigInt64(Number(opt5NoneOut) + offset, true)),
);
check(opt5None.join(",") === "1,0,0,0,0,0", `opt5 none ${opt5None}`);
console.log(`wasm_opt5_echo_norm=${opt5None.join(",")}`);
e.octo_free(opt5NoneOut);

const opt5FlagOut = e.octo_alloc(48n);
e.wasm_opt5_flag(opt5FlagOut, 0n, 0n, 0n, 0n, 0n, 5n);
const opt5Flag = [0, 8, 16, 24, 32, 40].map((offset) =>
  Number(dv().getBigInt64(Number(opt5FlagOut) + offset, true)),
);
check(opt5Flag.join(",") === "0,0,0,0,0,1", `opt5 flag ${opt5Flag}`);
console.log(`wasm_opt5_flag=${opt5Flag.join(",")}`);
e.octo_free(opt5FlagOut);

const opt5FlagInnerNoneOut = e.octo_alloc(48n);
e.wasm_opt5_flag(opt5FlagInnerNoneOut, 0n, 0n, 0n, 0n, 1n, 1n);
const opt5FlagInnerNone = [0, 8, 16, 24, 32, 40].map((offset) =>
  Number(dv().getBigInt64(Number(opt5FlagInnerNoneOut) + offset, true)),
);
check(
  opt5FlagInnerNone.join(",") === "0,0,0,0,1,0",
  `opt5 flag inner none ${opt5FlagInnerNone}`,
);
console.log(`wasm_opt5_flag_norm=${opt5FlagInnerNone.join(",")}`);
e.octo_free(opt5FlagInnerNoneOut);

// C ABI lists of depth-five nested scalar options (D365): 48-byte rows.
const opt5RowsEchoOut = e.octo_alloc(16n);
const opt5RowsEchoInput = allocOpt5Rows([
  [0, 0, 0, 0, 0, 4],
  [0, 0, 0, 0, 3, 7],
  [0, 0, 0, 2, 9, 11],
  [0, 0, 0, 0, 1, 5],
  [2, 9, 11, 13, 15, 17],
  [0, 0, 0, 0, 0, 0],
]);
e.wasm_opt5_rows_echo(
  opt5RowsEchoOut,
  opt5RowsEchoInput.ptr,
  BigInt(opt5RowsEchoInput.len),
);
const opt5RowsEcho = readOpt5Rows(opt5RowsEchoOut);
check(
  showOpt5Rows(opt5RowsEcho) ===
    "[0,0,0,0,0,4];[0,0,0,0,1,0];[0,0,0,1,0,0];[0,0,0,0,1,0];[1,0,0,0,0,0];[0,0,0,0,0,0]",
  `opt5 rows echo ${showOpt5Rows(opt5RowsEcho)}`,
);
console.log(`wasm_opt5_rows_echo=${showOpt5Rows(opt5RowsEcho)}`);
e.octo_free(opt5RowsEchoOut);

const opt5RowsMakeOut = e.octo_alloc(16n);
e.wasm_opt5_rows_make(opt5RowsMakeOut);
const opt5RowsMade = readOpt5Rows(opt5RowsMakeOut);
check(
  showOpt5Rows(opt5RowsMade) ===
    "[0,0,0,0,0,7];[0,0,0,0,1,0];[1,0,0,0,0,0]",
  `opt5 rows make ${showOpt5Rows(opt5RowsMade)}`,
);
console.log(`wasm_opt5_rows_make=${showOpt5Rows(opt5RowsMade)}`);
e.octo_free(opt5RowsMakeOut);


// C ABI scalar-payload user-enum values and list rows (D343/D344).
const shapeNextOut = e.octo_alloc(16n);
e.wasm_shape_next(shapeNextOut, 0n, 0n);
const shapeNextDot = readCEnumValue(shapeNextOut);
check(
  shapeNextDot.tag === 1 && shapeNextDot.payload === 1,
  `shape next dot ${shapeNextDot.tag}/${shapeNextDot.payload}`,
);
console.log(`wasm_shape_next_dot=[${shapeNextDot.tag},${shapeNextDot.payload}]`);
e.wasm_shape_next(shapeNextOut, 1n, 9n);
const shapeNextCircle = readCEnumValue(shapeNextOut);
check(
  shapeNextCircle.tag === 2 && shapeNextCircle.payload === 1,
  `shape next circle ${shapeNextCircle.tag}/${shapeNextCircle.payload}`,
);
console.log(`wasm_shape_next_circle=[${shapeNextCircle.tag},${shapeNextCircle.payload}]`);
e.wasm_shape_next(shapeNextOut, 2n, 0n);
const shapeNextFalse = readCEnumValue(shapeNextOut);
check(
  shapeNextFalse.tag === 0 && shapeNextFalse.payload === 0,
  `shape next false ${shapeNextFalse.tag}/${shapeNextFalse.payload}`,
);
console.log(`wasm_shape_next_false=[${shapeNextFalse.tag},${shapeNextFalse.payload}]`);
e.wasm_shape_next(shapeNextOut, 2n, 7n);
const shapeNextTrue = readCEnumValue(shapeNextOut);
check(
  shapeNextTrue.tag === 1 && shapeNextTrue.payload === 10,
  `shape next true ${shapeNextTrue.tag}/${shapeNextTrue.payload}`,
);
console.log(`wasm_shape_next_true=[${shapeNextTrue.tag},${shapeNextTrue.payload}]`);
e.octo_free(shapeNextOut);

const shapeDescribe = [
  [0, 0],
  [1, 5],
  [2, 1],
  [2, 0],
].map(([tag, payload]) => e.wasm_shape_describe(BigInt(tag), BigInt(payload)));
check(
  shapeDescribe.join(",") === "7,5,100,10",
  `shape describe ${shapeDescribe}`,
);
console.log(`wasm_shape_describe=${shapeDescribe.join(",")}`);

const unitOutBuf = e.octo_alloc(16n);
e.wasm_unit_echo(unitOutBuf, 5n, 9n);
const unitEcho = readCEnumValue(unitOutBuf);
check(
  unitEcho.tag === 1 && unitEcho.payload === 0,
  `unit echo ${unitEcho.tag}/${unitEcho.payload}`,
);
console.log(`wasm_unit_echo=[${unitEcho.tag},${unitEcho.payload}]`);
e.octo_free(unitOutBuf);

const shapeRowsSumInput = allocEnumRows([
  [0, 99],
  [1, 4],
  [2, 1],
  [2, 0],
  [9, 3],
]);
const shapeRowsSum = e.wasm_shape_rows_sum(
  shapeRowsSumInput.ptr,
  BigInt(shapeRowsSumInput.len),
);
check(shapeRowsSum === 2114n, `shape rows sum ${shapeRowsSum}`);
console.log(`wasm_shape_rows_sum=${shapeRowsSum}`);

const shapeRowsEchoOut = e.octo_alloc(16n);
const shapeRowsEchoInput = allocEnumRows([
  [0, 0],
  [1, 3],
  [2, 5],
  [7, 0],
]);
e.wasm_shape_rows_echo(
  shapeRowsEchoOut,
  shapeRowsEchoInput.ptr,
  BigInt(shapeRowsEchoInput.len),
);
const shapeRowsEcho = readEnumRows(shapeRowsEchoOut);
check(
  showEnumRows(shapeRowsEcho) === "[0,0];[1,3];[2,1];[2,0]",
  `shape rows echo ${showEnumRows(shapeRowsEcho)}`,
);
console.log(`wasm_shape_rows_echo=${showEnumRows(shapeRowsEcho)}`);
e.octo_free(shapeRowsEchoOut);

const shapeRowsMakeOut = e.octo_alloc(16n);
e.wasm_shape_rows_make(shapeRowsMakeOut);
const shapeRowsMade = readEnumRows(shapeRowsMakeOut);
check(
  showEnumRows(shapeRowsMade) === "[0,0];[1,5];[2,1]",
  `shape rows make ${showEnumRows(shapeRowsMade)}`,
);
console.log(`wasm_shape_rows_make=${showEnumRows(shapeRowsMade)}`);
e.octo_free(shapeRowsMakeOut);

const unitRowsMakeOut = e.octo_alloc(16n);
e.wasm_unit_rows_make(unitRowsMakeOut);
const unitRowsMade = readEnumRows(unitRowsMakeOut);
check(
  showEnumRows(unitRowsMade) === "[1,0];[0,0];[1,0]",
  `unit rows make ${showEnumRows(unitRowsMade)}`,
);
console.log(`wasm_unit_rows_make=${showEnumRows(unitRowsMade)}`);
e.octo_free(unitRowsMakeOut);


// C ABI standalone affine-payload user-enum values and list rows (D346/D347).
const payloadNextOut = e.octo_alloc(24n);
e.wasm_payload_next(payloadNextOut, 0n, 0n, 0n);
const payloadNextEmpty = readCEnumAffine(payloadNextOut);
check(
  payloadNextEmpty.tag === 1 && payloadNextEmpty.payload === 3 && payloadNextEmpty.len === 0,
  `payload next empty ${showAffineRow(payloadNextEmpty)}`,
);
check(
  e.wasm_payload_describe(0n, 0n, 0n) === 10n &&
    e.wasm_payload_describe(1n, 7n, 0n) === 27n &&
    e.wasm_payload_describe(2n, 1n, 0n) === 31n &&
    e.wasm_payload_describe(2n, 0n, 0n) === 30n,
  "payload describe scalar variants",
);
e.octo_free(payloadNextOut);

const payloadNextTextOut = e.octo_alloc(24n);
const payloadTextInput = allocString("hi");
e.wasm_payload_next(
  payloadNextTextOut,
  3n,
  BigInt(payloadTextInput.ptr),
  BigInt(payloadTextInput.len),
);
const payloadNextText = readCEnumAffine(payloadNextTextOut);
check(
  payloadNextText.tag === 3 && affineRowText(payloadNextText) === "[hi]",
  `payload next text ${showAffineRow(payloadNextText)}`,
);
freeAffineRow(payloadNextText);
e.octo_free(payloadNextTextOut);

const payloadNextLabelOut = e.octo_alloc(24n);
const payloadLabelInput = allocString("abc");
e.wasm_payload_next(
  payloadNextLabelOut,
  4n,
  BigInt(payloadLabelInput.ptr),
  BigInt(payloadLabelInput.len),
);
const payloadNextLabel = readCEnumAffine(payloadNextLabelOut);
check(
  payloadNextLabel.tag === 1 && payloadNextLabel.payload === 3 && payloadNextLabel.len === 0,
  `payload next label ${showAffineRow(payloadNextLabel)}`,
);
const payloadDescribeText = allocString("hi");
const payloadDescribeLabel = allocString("abcd");
check(
  e.wasm_payload_describe(
    3n,
    BigInt(payloadDescribeText.ptr),
    BigInt(payloadDescribeText.len),
  ) === 42n &&
    e.wasm_payload_describe(
      4n,
      BigInt(payloadDescribeLabel.ptr),
      BigInt(payloadDescribeLabel.len),
    ) === 54n,
  "payload describe string variants",
);
e.octo_free(payloadNextLabelOut);

const payloadBadOut = e.octo_alloc(24n);
const payloadBadInput = allocString("zz");
e.wasm_payload_next(
  payloadBadOut,
  99n,
  BigInt(payloadBadInput.ptr),
  BigInt(payloadBadInput.len),
);
const payloadBadNext = readCEnumAffine(payloadBadOut);
const payloadBadDescribeInput = allocString("z");
check(
  payloadBadNext.tag === 1 &&
    payloadBadNext.payload === 2 &&
    e.wasm_payload_describe(
      99n,
      BigInt(payloadBadDescribeInput.ptr),
      BigInt(payloadBadDescribeInput.len),
    ) === 51n,
  `payload out-of-range tag ${showAffineRow(payloadBadNext)}`,
);
e.octo_free(payloadBadOut);

const payloadMakeOut = e.octo_alloc(24n);
e.wasm_payload_make(payloadMakeOut);
const payloadMade = readCEnumAffine(payloadMakeOut);
check(
  payloadMade.tag === 3 && affineRowText(payloadMade) === "ab",
  `payload make ${showAffineRow(payloadMade)}`,
);
freeAffineRow(payloadMade);
e.octo_free(payloadMakeOut);

const payloadLitOut = e.octo_alloc(24n);
e.wasm_payload_lit(payloadLitOut);
const payloadLit = readCEnumAffine(payloadLitOut);
check(
  payloadLit.tag === 4 && affineRowText(payloadLit) === "lit",
  `payload lit ${showAffineRow(payloadLit)}`,
);
freeAffineRow(payloadLit);
e.octo_free(payloadLitOut);

const payloadRowsSumText = allocString("hi");
const payloadRowsSumLabel = allocString("abc");
const payloadRowsSumBad = allocString("zz");
const payloadRowsSumInput = allocAffineEnumRows([
  [0, 0, 0],
  [1, 4, 0],
  [2, 1, 0],
  [2, 7, 0],
  [3, BigInt(payloadRowsSumText.ptr), BigInt(payloadRowsSumText.len)],
  [4, BigInt(payloadRowsSumLabel.ptr), BigInt(payloadRowsSumLabel.len)],
  [99, BigInt(payloadRowsSumBad.ptr), BigInt(payloadRowsSumBad.len)],
]);
const payloadRowsSum = e.wasm_payload_rows_sum(
  payloadRowsSumInput.ptr,
  BigInt(payloadRowsSumInput.len),
);
check(payloadRowsSum === 243n, `payload rows sum ${payloadRowsSum}`);
console.log(`wasm_payload_rows_sum=${payloadRowsSum}`);

const payloadRowsEchoText = allocString("x");
const payloadRowsEchoLabel = allocString("y");
const payloadRowsEchoBad = allocString("q");
const payloadRowsEchoOut = e.octo_alloc(16n);
const payloadRowsEchoInput = allocAffineEnumRows([
  [0, 0, 0],
  [1, 3, 0],
  [2, 7, 0],
  [3, BigInt(payloadRowsEchoText.ptr), BigInt(payloadRowsEchoText.len)],
  [4, BigInt(payloadRowsEchoLabel.ptr), BigInt(payloadRowsEchoLabel.len)],
  [42, BigInt(payloadRowsEchoBad.ptr), BigInt(payloadRowsEchoBad.len)],
]);
e.wasm_payload_rows_echo(
  payloadRowsEchoOut,
  payloadRowsEchoInput.ptr,
  BigInt(payloadRowsEchoInput.len),
);
const payloadRowsEchoList = readCList(payloadRowsEchoOut);
const payloadRowsEcho = readAffineEnumRows(payloadRowsEchoList);
const payloadRowsEchoTextRows = payloadRowsEcho.map(showAffineRow).join(";");
check(
  payloadRowsEchoTextRows ===
    "[0,0,0];[1,3,0];[2,1,0];[3,x];[4,y];[4,q]",
  `payload rows echo ${payloadRowsEchoTextRows}`,
);
console.log(`wasm_payload_rows_echo=${payloadRowsEchoTextRows}`);
for (const row of payloadRowsEcho) freeAffineRow(row);
if (payloadRowsEchoList.ptr) e.octo_free(payloadRowsEchoList.ptr);
e.octo_free(payloadRowsEchoOut);

const payloadRowsMakeOut = e.octo_alloc(16n);
e.wasm_payload_rows_make(payloadRowsMakeOut);
const payloadRowsMakeList = readCList(payloadRowsMakeOut);
const payloadRowsMade = readAffineEnumRows(payloadRowsMakeList);
const payloadRowsMakeText = payloadRowsMade.map(showAffineRow).join(";");
check(
  payloadRowsMakeText === "[0,0,0];[1,4,0];[2,1,0];[3,xy];[4,zz]",
  `payload rows make ${payloadRowsMakeText}`,
);
console.log(`wasm_payload_rows_make=${payloadRowsMakeText}`);
for (const row of payloadRowsMade) freeAffineRow(row);
if (payloadRowsMakeList.ptr) e.octo_free(payloadRowsMakeList.ptr);
e.octo_free(payloadRowsMakeOut);

const tupleNextOut = e.octo_alloc(16n);
e.wasm_tuple2_next(tupleNextOut, 4n, 1n);
const tupleNextTrue = [
  Number(dv().getBigInt64(Number(tupleNextOut), true)),
  Number(dv().getBigInt64(Number(tupleNextOut) + 8, true)),
];
check(
  tupleNextTrue[0] === 1 && tupleNextTrue[1] === 5,
  `tuple2 next true ${tupleNextTrue}`,
);
console.log(`wasm_tuple2_next_true=${tupleNextTrue.join(",")}`);
e.octo_free(tupleNextOut);

const tupleNextFalseOut = e.octo_alloc(16n);
e.wasm_tuple2_next(tupleNextFalseOut, 4n, 0n);
const tupleNextFalse = [
  Number(dv().getBigInt64(Number(tupleNextFalseOut), true)),
  Number(dv().getBigInt64(Number(tupleNextFalseOut) + 8, true)),
];
check(
  tupleNextFalse[0] === 0 && tupleNextFalse[1] === 5,
  `tuple2 next false ${tupleNextFalse}`,
);
console.log(`wasm_tuple2_next_false=${tupleNextFalse.join(",")}`);
e.octo_free(tupleNextFalseOut);

const tupleMakeOut = e.octo_alloc(16n);
e.wasm_tuple2_make(tupleMakeOut);
const tupleMade = [
  Number(dv().getBigInt64(Number(tupleMakeOut), true)),
  Number(dv().getBigInt64(Number(tupleMakeOut) + 8, true)),
];
check(
  tupleMade[0] === 1 && tupleMade[1] === 7,
  `tuple2 make ${tupleMade}`,
);
console.log(`wasm_tuple2_make=${tupleMade.join(",")}`);
e.octo_free(tupleMakeOut);

const tupleNormRawOut = e.octo_alloc(16n);
e.wasm_tuple2_norm(tupleNormRawOut, 2n, 0n);
const tupleNormRaw = [
  Number(dv().getBigInt64(Number(tupleNormRawOut), true)),
  Number(dv().getBigInt64(Number(tupleNormRawOut) + 8, true)),
];
check(
  tupleNormRaw[0] === 0 && tupleNormRaw[1] === 1,
  `tuple2 norm raw ${tupleNormRaw}`,
);
console.log(`wasm_tuple2_norm_raw=${tupleNormRaw.join(",")}`);
e.octo_free(tupleNormRawOut);

const tupleNormZeroOut = e.octo_alloc(16n);
e.wasm_tuple2_norm(tupleNormZeroOut, 0n, -5n);
const tupleNormZero = [
  Number(dv().getBigInt64(Number(tupleNormZeroOut), true)),
  Number(dv().getBigInt64(Number(tupleNormZeroOut) + 8, true)),
];
check(
  tupleNormZero[0] === 1 && tupleNormZero[1] === 0,
  `tuple2 norm zero ${tupleNormZero}`,
);
console.log(`wasm_tuple2_norm_zero=${tupleNormZero.join(",")}`);
e.octo_free(tupleNormZeroOut);

const tupleRowsEchoOut = e.octo_alloc(16n);
const tupleRowsEchoInput = e.octo_alloc(32n);
dv().setBigInt64(Number(tupleRowsEchoInput), 4n, true);
dv().setBigInt64(Number(tupleRowsEchoInput) + 8, 7n, true);
dv().setBigInt64(Number(tupleRowsEchoInput) + 16, -5n, true);
dv().setBigInt64(Number(tupleRowsEchoInput) + 24, 0n, true);
e.wasm_tuple2_rows_echo(tupleRowsEchoOut, tupleRowsEchoInput, 2n);
const tupleRowsEcho = readCList(tupleRowsEchoOut);
const tupleRowsEchoText = [];
for (let index = 0; index < tupleRowsEcho.len; index += 1) {
  const base = tupleRowsEcho.ptr + index * 16;
  tupleRowsEchoText.push([
    Number(dv().getBigInt64(base, true)),
    Number(dv().getBigInt64(base + 8, true)),
  ]);
}
const tupleRowsEchoRendered = `${tupleRowsEcho.len}:${tupleRowsEchoText
  .map((row) => `[${row[0]},${row[1]}]`)
  .join(";")}`;
check(
  tupleRowsEchoRendered === "2:[4,1];[-5,0]",
  `tuple2 rows echo ${tupleRowsEchoRendered}`,
);
console.log(`wasm_tuple2_rows_echo=${tupleRowsEchoRendered}`);
if (tupleRowsEcho.ptr) e.octo_free(tupleRowsEcho.ptr);
e.octo_free(tupleRowsEchoOut);

const tupleRowsMakeOut = e.octo_alloc(16n);
e.wasm_tuple2_rows_make(tupleRowsMakeOut);
const tupleRowsMade = readCList(tupleRowsMakeOut);
const tupleRowsMadeText = [];
for (let index = 0; index < tupleRowsMade.len; index += 1) {
  const base = tupleRowsMade.ptr + index * 16;
  tupleRowsMadeText.push([
    Number(dv().getBigInt64(base, true)),
    Number(dv().getBigInt64(base + 8, true)),
  ]);
}
const tupleRowsMadeRendered = `${tupleRowsMade.len}:${tupleRowsMadeText
  .map((row) => `[${row[0]},${row[1]}]`)
  .join(";")}`;
check(
  tupleRowsMadeRendered === "2:[1,7];[0,2]",
  `tuple2 rows make ${tupleRowsMadeRendered}`,
);
console.log(`wasm_tuple2_rows_make=${tupleRowsMadeRendered}`);
if (tupleRowsMade.ptr) e.octo_free(tupleRowsMade.ptr);
e.octo_free(tupleRowsMakeOut);

const optTupleNextOut = e.octo_alloc(24n);
e.wasm_tuple2_opt_next(optTupleNextOut, 0n, 4n, 1n);
const optTupleNextTrue = readCMono(optTupleNextOut);
check(
  optTupleNextTrue.tag === 0 && optTupleNextTrue.a === 5 && optTupleNextTrue.b === 0,
  `tuple2 opt next true ${JSON.stringify(optTupleNextTrue)}`,
);
console.log(`wasm_tuple2_opt_next_true=${optTupleNextTrue.tag},${optTupleNextTrue.a},${optTupleNextTrue.b}`);
e.octo_free(optTupleNextOut);

const optTupleNextFalseOut = e.octo_alloc(24n);
e.wasm_tuple2_opt_next(optTupleNextFalseOut, 0n, 4n, 0n);
const optTupleNextFalse = readCMono(optTupleNextFalseOut);
check(
  optTupleNextFalse.tag === 0 && optTupleNextFalse.a === 5 && optTupleNextFalse.b === 1,
  `tuple2 opt next false ${JSON.stringify(optTupleNextFalse)}`,
);
console.log(`wasm_tuple2_opt_next_false=${optTupleNextFalse.tag},${optTupleNextFalse.a},${optTupleNextFalse.b}`);
e.octo_free(optTupleNextFalseOut);

const optTupleNextNoneOut = e.octo_alloc(24n);
e.wasm_tuple2_opt_next(optTupleNextNoneOut, 1n, 3n, 3n);
const optTupleNextNone = readCMono(optTupleNextNoneOut);
check(
  optTupleNextNone.tag === 1 && optTupleNextNone.a === 0 && optTupleNextNone.b === 0,
  `tuple2 opt next none ${JSON.stringify(optTupleNextNone)}`,
);
console.log(`wasm_tuple2_opt_next_none=${optTupleNextNone.tag},${optTupleNextNone.a},${optTupleNextNone.b}`);
e.octo_free(optTupleNextNoneOut);

const optTupleMakeOut = e.octo_alloc(24n);
e.wasm_tuple2_opt_make(optTupleMakeOut);
const optTupleMade = readCMono(optTupleMakeOut);
check(
  optTupleMade.tag === 0 && optTupleMade.a === 1 && optTupleMade.b === 7,
  `tuple2 opt make ${JSON.stringify(optTupleMade)}`,
);
console.log(`wasm_tuple2_opt_make=${optTupleMade.tag},${optTupleMade.a},${optTupleMade.b}`);
e.octo_free(optTupleMakeOut);

const optTupleNoneOut = e.octo_alloc(24n);
e.wasm_tuple2_opt_none(optTupleNoneOut);
const optTupleNone = readCMono(optTupleNoneOut);
check(
  optTupleNone.tag === 1 && optTupleNone.a === 0 && optTupleNone.b === 0,
  `tuple2 opt none ${JSON.stringify(optTupleNone)}`,
);
console.log(`wasm_tuple2_opt_none=${optTupleNone.tag},${optTupleNone.a},${optTupleNone.b}`);
e.octo_free(optTupleNoneOut);

const resTupleOkOut = e.octo_alloc(24n);
e.wasm_tuple2_res_next(resTupleOkOut, 0n, 4n, 1n);
const resTupleOk = readCMono(resTupleOkOut);
check(
  resTupleOk.tag === 1 && resTupleOk.a === 5 && resTupleOk.b === 1,
  `tuple2 res next ok ${JSON.stringify(resTupleOk)}`,
);
console.log(`wasm_tuple2_res_next_ok=${resTupleOk.tag},${resTupleOk.a},${resTupleOk.b}`);
e.octo_free(resTupleOkOut);

const resTupleErrOut = e.octo_alloc(24n);
e.wasm_tuple2_res_next(resTupleErrOut, 1n, 1n, 6n);
const resTupleErr = readCMono(resTupleErrOut);
check(
  resTupleErr.tag === 0 && resTupleErr.a === 1 && resTupleErr.b === 7,
  `tuple2 res next err ${JSON.stringify(resTupleErr)}`,
);
console.log(`wasm_tuple2_res_next_err=${resTupleErr.tag},${resTupleErr.a},${resTupleErr.b}`);
e.octo_free(resTupleErrOut);

const resTupleMakeOut = e.octo_alloc(24n);
e.wasm_tuple2_res_make(resTupleMakeOut);
const resTupleMade = readCMono(resTupleMakeOut);
check(
  resTupleMade.tag === 1 && resTupleMade.a === 5 && resTupleMade.b === 1,
  `tuple2 res make ${JSON.stringify(resTupleMade)}`,
);
console.log(`wasm_tuple2_res_make=${resTupleMade.tag},${resTupleMade.a},${resTupleMade.b}`);
e.octo_free(resTupleMakeOut);

function allocT2MonoRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 24 || 8));
  rows.forEach((row, index) => {
    const base = Number(ptr) + index * 24;
    dv().setBigInt64(base, BigInt(row[0]), true);
    dv().setBigInt64(base + 8, BigInt(row[1]), true);
    dv().setBigInt64(base + 16, BigInt(row[2]), true);
  });
  return { ptr, len: rows.length };
}

function renderT2MonoRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 24;
    rows.push([
      Number(dv().getBigInt64(base, true)),
      Number(dv().getBigInt64(base + 8, true)),
      Number(dv().getBigInt64(base + 16, true)),
    ]);
  }
  return `${list.len}:${rows
    .map((row) => `${row[0]}:[${row[1]},${row[2]}]`)
    .join(";")}`;
}

const t2OptRowsEchoOut = e.octo_alloc(16n);
const t2OptRowsEchoIn = allocT2MonoRows([
  [0, 4, 9],
  [7, 3, 4],
  [0, -2, 0],
]);
e.wasm_tuple2_opt_rows_echo(t2OptRowsEchoOut, t2OptRowsEchoIn.ptr, BigInt(t2OptRowsEchoIn.len));
const t2OptRowsEchoList = readCList(t2OptRowsEchoOut);
const t2OptRowsEchoRendered = renderT2MonoRows(t2OptRowsEchoList);
check(
  t2OptRowsEchoRendered === "3:0:[4,1];1:[0,0];0:[-2,0]",
  `tuple2 opt rows echo ${t2OptRowsEchoRendered}`,
);
console.log(`wasm_tuple2_opt_rows_echo=${t2OptRowsEchoRendered}`);
if (t2OptRowsEchoList.ptr) e.octo_free(t2OptRowsEchoList.ptr);
e.octo_free(t2OptRowsEchoOut);

const t2OptRowsMakeOut = e.octo_alloc(16n);
e.wasm_tuple2_opt_rows_make(t2OptRowsMakeOut);
const t2OptRowsMakeList = readCList(t2OptRowsMakeOut);
const t2OptRowsMakeRendered = renderT2MonoRows(t2OptRowsMakeList);
check(
  t2OptRowsMakeRendered === "2:0:[1,7];1:[0,0]",
  `tuple2 opt rows make ${t2OptRowsMakeRendered}`,
);
console.log(`wasm_tuple2_opt_rows_make=${t2OptRowsMakeRendered}`);
if (t2OptRowsMakeList.ptr) e.octo_free(t2OptRowsMakeList.ptr);
e.octo_free(t2OptRowsMakeOut);

const t2ResRowsEchoOut = e.octo_alloc(16n);
const t2ResRowsEchoIn = allocT2MonoRows([
  [0, 1, 9],
  [1, 5, 0],
  [9, 7, 3],
]);
e.wasm_tuple2_res_rows_echo(t2ResRowsEchoOut, t2ResRowsEchoIn.ptr, BigInt(t2ResRowsEchoIn.len));
const t2ResRowsEchoList = readCList(t2ResRowsEchoOut);
const t2ResRowsEchoRendered = renderT2MonoRows(t2ResRowsEchoList);
check(
  t2ResRowsEchoRendered === "3:0:[1,1];1:[1,0];1:[1,3]",
  `tuple2 res rows echo ${t2ResRowsEchoRendered}`,
);
console.log(`wasm_tuple2_res_rows_echo=${t2ResRowsEchoRendered}`);
if (t2ResRowsEchoList.ptr) e.octo_free(t2ResRowsEchoList.ptr);
e.octo_free(t2ResRowsEchoOut);

const t2ResRowsMakeOut = e.octo_alloc(16n);
e.wasm_tuple2_res_rows_make(t2ResRowsMakeOut);
const t2ResRowsMakeList = readCList(t2ResRowsMakeOut);
const t2ResRowsMakeRendered = renderT2MonoRows(t2ResRowsMakeList);
check(
  t2ResRowsMakeRendered === "2:0:[1,3];1:[5,0]",
  `tuple2 res rows make ${t2ResRowsMakeRendered}`,
);
console.log(`wasm_tuple2_res_rows_make=${t2ResRowsMakeRendered}`);
if (t2ResRowsMakeList.ptr) e.octo_free(t2ResRowsMakeList.ptr);
e.octo_free(t2ResRowsMakeOut);

function readCStruct2(out) {
  const base = Number(out);
  return {
    a: Number(dv().getBigInt64(base, true)),
    b: Number(dv().getBigInt64(base + 8, true)),
  };
}

const structNextOut = e.octo_alloc(16n);
e.wasm_struct2_next(structNextOut, 4n, 1n);
const structNextTrue = readCStruct2(structNextOut);
check(
  structNextTrue.a === 5 && structNextTrue.b === 0,
  `struct2 next true ${JSON.stringify(structNextTrue)}`,
);
console.log(`wasm_struct2_next_true=${structNextTrue.a},${structNextTrue.b}`);
e.octo_free(structNextOut);

const structNextFalseOut = e.octo_alloc(16n);
e.wasm_struct2_next(structNextFalseOut, 4n, 0n);
const structNextFalse = readCStruct2(structNextFalseOut);
check(
  structNextFalse.a === 5 && structNextFalse.b === 1,
  `struct2 next false ${JSON.stringify(structNextFalse)}`,
);
console.log(`wasm_struct2_next_false=${structNextFalse.a},${structNextFalse.b}`);
e.octo_free(structNextFalseOut);

const structNextNormOut = e.octo_alloc(16n);
e.wasm_struct2_next(structNextNormOut, 10n, -7n);
const structNextNorm = readCStruct2(structNextNormOut);
check(
  structNextNorm.a === 11 && structNextNorm.b === 0,
  `struct2 next norm ${JSON.stringify(structNextNorm)}`,
);
console.log(`wasm_struct2_next_norm=${structNextNorm.a},${structNextNorm.b}`);
e.octo_free(structNextNormOut);

const structMakeOut = e.octo_alloc(16n);
e.wasm_struct2_make(structMakeOut);
const structMade = readCStruct2(structMakeOut);
check(
  structMade.a === 7 && structMade.b === 1,
  `struct2 make ${JSON.stringify(structMade)}`,
);
console.log(`wasm_struct2_make=${structMade.a},${structMade.b}`);
e.octo_free(structMakeOut);

const structFlagOut = e.octo_alloc(16n);
e.wasm_struct1_norm(structFlagOut, 7n, 99n);
const structFlagTrue = readCStruct2(structFlagOut);
check(
  structFlagTrue.a === 1 && structFlagTrue.b === 0,
  `struct1 norm true ${JSON.stringify(structFlagTrue)}`,
);
console.log(`wasm_struct1_norm_true=${structFlagTrue.a},${structFlagTrue.b}`);
e.octo_free(structFlagOut);

const structFlagZeroOut = e.octo_alloc(16n);
e.wasm_struct1_norm(structFlagZeroOut, 0n, 99n);
const structFlagFalse = readCStruct2(structFlagZeroOut);
check(
  structFlagFalse.a === 0 && structFlagFalse.b === 0,
  `struct1 norm false ${JSON.stringify(structFlagFalse)}`,
);
console.log(`wasm_struct1_norm_false=${structFlagFalse.a},${structFlagFalse.b}`);
e.octo_free(structFlagZeroOut);

function readStructRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 16;
    rows.push([
      Number(dv().getBigInt64(base, true)),
      Number(dv().getBigInt64(base + 8, true)),
    ]);
  }
  return `${list.len}:${rows.map((row) => `[${row[0]},${row[1]}]`).join(";")}`;
}

const structRowsEchoOut = e.octo_alloc(16n);
const structRowsEchoInput = e.octo_alloc(32n);
dv().setBigInt64(Number(structRowsEchoInput), 4n, true);
dv().setBigInt64(Number(structRowsEchoInput) + 8, 7n, true);
dv().setBigInt64(Number(structRowsEchoInput) + 16, -5n, true);
dv().setBigInt64(Number(structRowsEchoInput) + 24, 0n, true);
e.wasm_struct_rows_echo(structRowsEchoOut, structRowsEchoInput, 2n);
const structRowsEcho = readCList(structRowsEchoOut);
const structRowsEchoRendered = readStructRows(structRowsEcho);
check(
  structRowsEchoRendered === "2:[4,1];[-5,0]",
  `struct rows echo ${structRowsEchoRendered}`,
);
console.log(`wasm_struct_rows_echo=${structRowsEchoRendered}`);
if (structRowsEcho.ptr) e.octo_free(structRowsEcho.ptr);
e.octo_free(structRowsEchoOut);

const structRowsMakeOut = e.octo_alloc(16n);
e.wasm_struct_rows_make(structRowsMakeOut);
const structRowsMade = readCList(structRowsMakeOut);
const structRowsMadeRendered = readStructRows(structRowsMade);
check(
  structRowsMadeRendered === "2:[4,1];[-2,0]",
  `struct rows make ${structRowsMadeRendered}`,
);
console.log(`wasm_struct_rows_make=${structRowsMadeRendered}`);
if (structRowsMade.ptr) e.octo_free(structRowsMade.ptr);
e.octo_free(structRowsMakeOut);

function readCStruct4(out) {
  const base = Number(out);
  return {
    a: Number(dv().getBigInt64(base, true)),
    b: Number(dv().getBigInt64(base + 8, true)),
    c: Number(dv().getBigInt64(base + 16, true)),
    d: Number(dv().getBigInt64(base + 24, true)),
  };
}

function readStruct4Rows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 32;
    rows.push([
      Number(dv().getBigInt64(base, true)),
      Number(dv().getBigInt64(base + 8, true)),
      Number(dv().getBigInt64(base + 16, true)),
      Number(dv().getBigInt64(base + 24, true)),
    ]);
  }
  return `${list.len}:${rows.map((row) => `[${row[0]},${row[1]},${row[2]},${row[3]}]`).join(';')}`;
}

const struct4NextOut = e.octo_alloc(32n);
e.wasm_struct4_next(struct4NextOut, 4n, 1n, 9n, 0n);
const struct4NextTrue = readCStruct4(struct4NextOut);
check(
  struct4NextTrue.a === 5 &&
    struct4NextTrue.b === 0 &&
    struct4NextTrue.c === 8 &&
    struct4NextTrue.d === 0,
  `struct4 next true ${JSON.stringify(struct4NextTrue)}`,
);
console.log(
  `wasm_struct4_next_true=${struct4NextTrue.a},${struct4NextTrue.b},${struct4NextTrue.c},${struct4NextTrue.d}`,
);
e.octo_free(struct4NextOut);

const struct4NextNormOut = e.octo_alloc(32n);
e.wasm_struct4_next(struct4NextNormOut, 10n, -7n, 2n, 99n);
const struct4NextNorm = readCStruct4(struct4NextNormOut);
check(
  struct4NextNorm.a === 11 &&
    struct4NextNorm.b === 0 &&
    struct4NextNorm.c === 1 &&
    struct4NextNorm.d === 1,
  `struct4 next norm ${JSON.stringify(struct4NextNorm)}`,
);
console.log(
  `wasm_struct4_next_norm=${struct4NextNorm.a},${struct4NextNorm.b},${struct4NextNorm.c},${struct4NextNorm.d}`,
);
e.octo_free(struct4NextNormOut);

const struct4MakeOut = e.octo_alloc(32n);
e.wasm_struct4_make(struct4MakeOut);
const struct4Made = readCStruct4(struct4MakeOut);
check(
  struct4Made.a === 3 && struct4Made.b === 1 && struct4Made.c === -4 && struct4Made.d === 0,
  `struct4 make ${JSON.stringify(struct4Made)}`,
);
console.log(
  `wasm_struct4_make=${struct4Made.a},${struct4Made.b},${struct4Made.c},${struct4Made.d}`,
);
e.octo_free(struct4MakeOut);

const struct4RowsEchoOut = e.octo_alloc(16n);
const struct4RowsEchoInput = e.octo_alloc(64n);
dv().setBigInt64(Number(struct4RowsEchoInput), 4n, true);
dv().setBigInt64(Number(struct4RowsEchoInput) + 8, 7n, true);
dv().setBigInt64(Number(struct4RowsEchoInput) + 16, -5n, true);
dv().setBigInt64(Number(struct4RowsEchoInput) + 24, 0n, true);
dv().setBigInt64(Number(struct4RowsEchoInput) + 32, 1n, true);
dv().setBigInt64(Number(struct4RowsEchoInput) + 40, 0n, true);
dv().setBigInt64(Number(struct4RowsEchoInput) + 48, 2n, true);
dv().setBigInt64(Number(struct4RowsEchoInput) + 56, 9n, true);
e.wasm_struct4_rows_echo(struct4RowsEchoOut, struct4RowsEchoInput, 2n);
const struct4RowsEchoList = readCList(struct4RowsEchoOut);
const struct4RowsEchoRendered = readStruct4Rows(struct4RowsEchoList);
check(
  struct4RowsEchoRendered === "2:[4,1,-5,0];[1,0,2,1]",
  `struct4 rows echo ${struct4RowsEchoRendered}`,
);
console.log(`wasm_struct4_rows_echo=${struct4RowsEchoRendered}`);
if (struct4RowsEchoList.ptr) e.octo_free(struct4RowsEchoList.ptr);
e.octo_free(struct4RowsEchoOut);

const struct4RowsMakeOut = e.octo_alloc(16n);
e.wasm_struct4_rows_make(struct4RowsMakeOut);
const struct4RowsMakeList = readCList(struct4RowsMakeOut);
const struct4RowsMakeRendered = readStruct4Rows(struct4RowsMakeList);
check(
  struct4RowsMakeRendered === "2:[1,1,2,0];[-3,0,4,1]",
  `struct4 rows make ${struct4RowsMakeRendered}`,
);
console.log(`wasm_struct4_rows_make=${struct4RowsMakeRendered}`);
if (struct4RowsMakeList.ptr) e.octo_free(struct4RowsMakeList.ptr);
e.octo_free(struct4RowsMakeOut);

const flagRowsEchoOut = e.octo_alloc(16n);
const flagRowsEchoInput = e.octo_alloc(32n);
dv().setBigInt64(Number(flagRowsEchoInput), 7n, true);
dv().setBigInt64(Number(flagRowsEchoInput) + 8, 4n, true);
dv().setBigInt64(Number(flagRowsEchoInput) + 16, 0n, true);
dv().setBigInt64(Number(flagRowsEchoInput) + 24, -3n, true);
e.wasm_flag_rows_echo(flagRowsEchoOut, flagRowsEchoInput, 2n);
const flagRowsEcho = readCList(flagRowsEchoOut);
const flagRowsEchoRendered = readStructRows(flagRowsEcho);
check(
  flagRowsEchoRendered === "2:[1,0];[0,0]",
  `flag rows echo ${flagRowsEchoRendered}`,
);
console.log(`wasm_flag_rows_echo=${flagRowsEchoRendered}`);
if (flagRowsEcho.ptr) e.octo_free(flagRowsEcho.ptr);
e.octo_free(flagRowsEchoOut);

const structOptNextOut = e.octo_alloc(24n);
e.wasm_struct2_opt_next(structOptNextOut, 0n, 4n, 1n);
const structOptNextTrue = readCMono(structOptNextOut);
check(
  structOptNextTrue.tag === 0 && structOptNextTrue.a === 5 && structOptNextTrue.b === 0,
  `struct opt next true ${JSON.stringify(structOptNextTrue)}`,
);
console.log(`wasm_struct2_opt_next_true=${structOptNextTrue.tag},${structOptNextTrue.a},${structOptNextTrue.b}`);
e.octo_free(structOptNextOut);

const structOptNextFalseOut = e.octo_alloc(24n);
e.wasm_struct2_opt_next(structOptNextFalseOut, 0n, 4n, 0n);
const structOptNextFalse = readCMono(structOptNextFalseOut);
check(
  structOptNextFalse.tag === 0 && structOptNextFalse.a === 5 && structOptNextFalse.b === 1,
  `struct opt next false ${JSON.stringify(structOptNextFalse)}`,
);
console.log(`wasm_struct2_opt_next_false=${structOptNextFalse.tag},${structOptNextFalse.a},${structOptNextFalse.b}`);
e.octo_free(structOptNextFalseOut);

const structOptNextNoneOut = e.octo_alloc(24n);
e.wasm_struct2_opt_next(structOptNextNoneOut, 7n, 3n, 3n);
const structOptNextNone = readCMono(structOptNextNoneOut);
check(
  structOptNextNone.tag === 1 && structOptNextNone.a === 0 && structOptNextNone.b === 0,
  `struct opt next none ${JSON.stringify(structOptNextNone)}`,
);
console.log(`wasm_struct2_opt_next_none=${structOptNextNone.tag},${structOptNextNone.a},${structOptNextNone.b}`);
e.octo_free(structOptNextNoneOut);

const structOptMakeOut = e.octo_alloc(24n);
e.wasm_struct2_opt_make(structOptMakeOut);
const structOptMade = readCMono(structOptMakeOut);
check(
  structOptMade.tag === 0 && structOptMade.a === 1 && structOptMade.b === 0,
  `struct opt make ${JSON.stringify(structOptMade)}`,
);
console.log(`wasm_struct2_opt_make=${structOptMade.tag},${structOptMade.a},${structOptMade.b}`);
e.octo_free(structOptMakeOut);

const structOptNoneOut = e.octo_alloc(24n);
e.wasm_struct2_opt_none(structOptNoneOut);
const structOptNone = readCMono(structOptNoneOut);
check(
  structOptNone.tag === 1 && structOptNone.a === 0 && structOptNone.b === 0,
  `struct opt none ${JSON.stringify(structOptNone)}`,
);
console.log(`wasm_struct2_opt_none=${structOptNone.tag},${structOptNone.a},${structOptNone.b}`);
e.octo_free(structOptNoneOut);

const structResOkOut = e.octo_alloc(24n);
e.wasm_struct2_res_next(structResOkOut, 0n, 4n, 1n);
const structResOk = readCMono(structResOkOut);
check(
  structResOk.tag === 1 && structResOk.a === 5 && structResOk.b === 1,
  `struct res next ok ${JSON.stringify(structResOk)}`,
);
console.log(`wasm_struct2_res_next_ok=${structResOk.tag},${structResOk.a},${structResOk.b}`);
e.octo_free(structResOkOut);

const structResErrOut = e.octo_alloc(24n);
e.wasm_struct2_res_next(structResErrOut, 9n, -7n, 99n);
const structResErr = readCMono(structResErrOut);
check(
  structResErr.tag === 0 && structResErr.a === 0 && structResErr.b === 0,
  `struct res next err ${JSON.stringify(structResErr)}`,
);
console.log(`wasm_struct2_res_next_err=${structResErr.tag},${structResErr.a},${structResErr.b}`);
e.octo_free(structResErrOut);

const structResMakeOut = e.octo_alloc(24n);
e.wasm_struct2_res_make(structResMakeOut);
const structResMade = readCMono(structResMakeOut);
check(
  structResMade.tag === 1 && structResMade.a === 5 && structResMade.b === 1,
  `struct res make ${JSON.stringify(structResMade)}`,
);
console.log(`wasm_struct2_res_make=${structResMade.tag},${structResMade.a},${structResMade.b}`);
e.octo_free(structResMakeOut);

const structOptRowsEchoOut = e.octo_alloc(16n);
const structOptRowsEchoIn = allocT2MonoRows([
  [0, 4, 9],
  [7, 3, 4],
  [0, -2, 0],
]);
e.wasm_struct2_opt_rows_echo(structOptRowsEchoOut, structOptRowsEchoIn.ptr, BigInt(structOptRowsEchoIn.len));
const structOptRowsEchoList = readCList(structOptRowsEchoOut);
const structOptRowsEchoRendered = renderT2MonoRows(structOptRowsEchoList);
check(
  structOptRowsEchoRendered === "3:0:[4,1];1:[0,0];0:[-2,0]",
  `struct opt rows echo ${structOptRowsEchoRendered}`,
);
console.log(`wasm_struct2_opt_rows_echo=${structOptRowsEchoRendered}`);
if (structOptRowsEchoList.ptr) e.octo_free(structOptRowsEchoList.ptr);
e.octo_free(structOptRowsEchoOut);

const structOptRowsMakeOut = e.octo_alloc(16n);
e.wasm_struct2_opt_rows_make(structOptRowsMakeOut);
const structOptRowsMakeList = readCList(structOptRowsMakeOut);
const structOptRowsMakeRendered = renderT2MonoRows(structOptRowsMakeList);
check(
  structOptRowsMakeRendered === "2:0:[1,0];1:[0,0]",
  `struct opt rows make ${structOptRowsMakeRendered}`,
);
console.log(`wasm_struct2_opt_rows_make=${structOptRowsMakeRendered}`);
if (structOptRowsMakeList.ptr) e.octo_free(structOptRowsMakeList.ptr);
e.octo_free(structOptRowsMakeOut);

const structResRowsEchoOut = e.octo_alloc(16n);
const structResRowsEchoIn = allocT2MonoRows([
  [0, 5, 9],
  [4, 7, 99],
]);
e.wasm_struct2_res_rows_echo(structResRowsEchoOut, structResRowsEchoIn.ptr, BigInt(structResRowsEchoIn.len));
const structResRowsEchoList = readCList(structResRowsEchoOut);
const structResRowsEchoRendered = renderT2MonoRows(structResRowsEchoList);
check(
  structResRowsEchoRendered === "2:0:[5,1];1:[1,0]",
  `struct res rows echo ${structResRowsEchoRendered}`,
);
console.log(`wasm_struct2_res_rows_echo=${structResRowsEchoRendered}`);
if (structResRowsEchoList.ptr) e.octo_free(structResRowsEchoList.ptr);
e.octo_free(structResRowsEchoOut);

const structResRowsMakeOut = e.octo_alloc(16n);
e.wasm_struct2_res_rows_make(structResRowsMakeOut);
const structResRowsMakeList = readCList(structResRowsMakeOut);
const structResRowsMakeRendered = renderT2MonoRows(structResRowsMakeList);
check(
  structResRowsMakeRendered === "2:0:[1,0];1:[5,1]",
  `struct res rows make ${structResRowsMakeRendered}`,
);
console.log(`wasm_struct2_res_rows_make=${structResRowsMakeRendered}`);
if (structResRowsMakeList.ptr) e.octo_free(structResRowsMakeList.ptr);
e.octo_free(structResRowsMakeOut);

function checkEnumOption(label, out, tag, inner, payload) {
  const value = readCMono(out);
  check(
    value.tag === tag && value.a === inner && value.b === payload,
    `enum option ${label} ${JSON.stringify(value)}`,
  );
  console.log(`wasm_enum_opt_${label}=${value.tag},${value.a},${value.b}`);
}

const enumOptDotOut = e.octo_alloc(24n);
e.wasm_enum_opt_next(enumOptDotOut, 0n, 0n, 99n);
checkEnumOption("dot", enumOptDotOut, 0, 1, 1);
e.octo_free(enumOptDotOut);

const enumOptCircleOut = e.octo_alloc(24n);
e.wasm_enum_opt_next(enumOptCircleOut, 0n, 1n, 4n);
checkEnumOption("circle", enumOptCircleOut, 0, 2, 1);
e.octo_free(enumOptCircleOut);

const enumOptNegOut = e.octo_alloc(24n);
e.wasm_enum_opt_next(enumOptNegOut, 0n, 1n, -2n);
checkEnumOption("neg", enumOptNegOut, 0, 2, 0);
e.octo_free(enumOptNegOut);

const enumOptFlagOut = e.octo_alloc(24n);
e.wasm_enum_opt_next(enumOptFlagOut, 0n, 2n, 5n);
checkEnumOption("flag", enumOptFlagOut, 0, 1, 10);
e.octo_free(enumOptFlagOut);

const enumOptFlagZeroOut = e.octo_alloc(24n);
e.wasm_enum_opt_next(enumOptFlagZeroOut, 0n, 2n, 0n);
checkEnumOption("flag_zero", enumOptFlagZeroOut, 0, 0, 0);
e.octo_free(enumOptFlagZeroOut);

const enumOptNoneOut = e.octo_alloc(24n);
e.wasm_enum_opt_next(enumOptNoneOut, 7n, 1n, 3n);
checkEnumOption("none", enumOptNoneOut, 1, 0, 0);
e.octo_free(enumOptNoneOut);

const enumOptBadOut = e.octo_alloc(24n);
e.wasm_enum_opt_next(enumOptBadOut, 0n, 42n, 9n);
checkEnumOption("bad", enumOptBadOut, 0, 1, 10);
e.octo_free(enumOptBadOut);

const enumOptMakeOut = e.octo_alloc(24n);
e.wasm_enum_opt_make(enumOptMakeOut);
checkEnumOption("make", enumOptMakeOut, 0, 2, 1);
e.octo_free(enumOptMakeOut);

const enumOptNoneMakeOut = e.octo_alloc(24n);
e.wasm_enum_opt_none(enumOptNoneMakeOut);
checkEnumOption("none_make", enumOptNoneMakeOut, 1, 0, 0);
e.octo_free(enumOptNoneMakeOut);

function checkEnumResult(label, out, tag, inner, payload) {
  const value = readCMono(out);
  check(
    value.tag === tag && value.a === inner && value.b === payload,
    `enum result ${label} ${JSON.stringify(value)}`,
  );
  console.log(`wasm_enum_res_${label}=${value.tag},${value.a},${value.b}`);
}

const enumResDotOut = e.octo_alloc(24n);
e.wasm_enum_res_next(enumResDotOut, 0n, 0n, 0n);
checkEnumResult("dot", enumResDotOut, 1, 1, 3);
e.octo_free(enumResDotOut);

const enumResCircleOut = e.octo_alloc(24n);
e.wasm_enum_res_next(enumResCircleOut, 0n, 1n, 4n);
checkEnumResult("circle", enumResCircleOut, 1, 2, 1);
e.octo_free(enumResCircleOut);

const enumResNegOut = e.octo_alloc(24n);
e.wasm_enum_res_next(enumResNegOut, 0n, 1n, -1n);
checkEnumResult("neg", enumResNegOut, 1, 2, 0);
e.octo_free(enumResNegOut);

const enumResFlagOut = e.octo_alloc(24n);
e.wasm_enum_res_next(enumResFlagOut, 0n, 2n, 7n);
checkEnumResult("flag", enumResFlagOut, 0, 1, 0);
e.octo_free(enumResFlagOut);

const enumResFlagZeroOut = e.octo_alloc(24n);
e.wasm_enum_res_next(enumResFlagZeroOut, 0n, 2n, 0n);
checkEnumResult("flag_zero", enumResFlagZeroOut, 0, 0, 0);
e.octo_free(enumResFlagZeroOut);

const enumResUnitAOut = e.octo_alloc(24n);
e.wasm_enum_res_next(enumResUnitAOut, 1n, 0n, 9n);
checkEnumResult("unit_a", enumResUnitAOut, 0, 1, 0);
e.octo_free(enumResUnitAOut);

const enumResUnitBOut = e.octo_alloc(24n);
e.wasm_enum_res_next(enumResUnitBOut, 1n, 1n, 9n);
checkEnumResult("unit_b", enumResUnitBOut, 0, 0, 0);
e.octo_free(enumResUnitBOut);

const enumResErrBadOut = e.octo_alloc(24n);
e.wasm_enum_res_next(enumResErrBadOut, 9n, 1n, 4n);
checkEnumResult("err_bad", enumResErrBadOut, 0, 0, 0);
e.octo_free(enumResErrBadOut);

const enumResInnerBadOut = e.octo_alloc(24n);
e.wasm_enum_res_next(enumResInnerBadOut, 1n, 7n, 2n);
checkEnumResult("inner_bad", enumResInnerBadOut, 0, 0, 0);
e.octo_free(enumResInnerBadOut);

const enumResMakeOut = e.octo_alloc(24n);
e.wasm_enum_res_make(enumResMakeOut);
checkEnumResult("make", enumResMakeOut, 1, 1, 5);
e.octo_free(enumResMakeOut);

function checkBuiltinEnum(label, out, tag, inner, payload) {
  const value = readCMono(out);
  check(
    value.tag === tag && value.a === inner && value.b === payload,
    `builtin enum ${label} ${JSON.stringify(value)}`,
  );
  console.log(`wasm_builtin_enum_${label}=${value.tag},${value.a},${value.b}`);
}

const boptEchoOkOut = e.octo_alloc(24n);
e.wasm_bopt_echo(boptEchoOkOut, 0n, 0n, 5n);
checkBuiltinEnum("bopt_ok", boptEchoOkOut, 0, 0, 5);
e.octo_free(boptEchoOkOut);

const boptEchoErrFalseOut = e.octo_alloc(24n);
e.wasm_bopt_echo(boptEchoErrFalseOut, 0n, 1n, 0n);
checkBuiltinEnum("bopt_err_false", boptEchoErrFalseOut, 0, 1, 0);
e.octo_free(boptEchoErrFalseOut);

const boptEchoNoneOut = e.octo_alloc(24n);
e.wasm_bopt_echo(boptEchoNoneOut, 4n, 0n, 5n);
checkBuiltinEnum("bopt_none", boptEchoNoneOut, 1, 0, 0);
e.octo_free(boptEchoNoneOut);

const boptEchoBadInnerOut = e.octo_alloc(24n);
e.wasm_bopt_echo(boptEchoBadInnerOut, 0n, 7n, 3n);
checkBuiltinEnum("bopt_bad_inner", boptEchoBadInnerOut, 0, 1, 1);
e.octo_free(boptEchoBadInnerOut);

const boptMakeOkOut = e.octo_alloc(24n);
e.wasm_bopt_make(boptMakeOkOut, 0n);
checkBuiltinEnum("bopt_make_ok", boptMakeOkOut, 0, 0, 9);
e.octo_free(boptMakeOkOut);

const boptMakeErrOut = e.octo_alloc(24n);
e.wasm_bopt_make(boptMakeErrOut, 1n);
checkBuiltinEnum("bopt_make_err", boptMakeErrOut, 0, 1, 1);
e.octo_free(boptMakeErrOut);

const boptMakeNoneOut = e.octo_alloc(24n);
e.wasm_bopt_make(boptMakeNoneOut, 2n);
checkBuiltinEnum("bopt_make_none", boptMakeNoneOut, 1, 0, 0);
e.octo_free(boptMakeNoneOut);

const bresEchoOkOut = e.octo_alloc(24n);
e.wasm_bres_echo(bresEchoOkOut, 0n, 0n, 6n);
checkBuiltinEnum("bres_ok_some", bresEchoOkOut, 0, 0, 6);
e.octo_free(bresEchoOkOut);

const bresEchoOkNoneOut = e.octo_alloc(24n);
e.wasm_bres_echo(bresEchoOkNoneOut, 0n, 1n, 7n);
checkBuiltinEnum("bres_ok_none", bresEchoOkNoneOut, 0, 1, 0);
e.octo_free(bresEchoOkNoneOut);

const bresEchoErrOkOut = e.octo_alloc(24n);
e.wasm_bres_echo(bresEchoErrOkOut, 1n, 0n, 5n);
checkBuiltinEnum("bres_err_ok", bresEchoErrOkOut, 1, 0, 1);
e.octo_free(bresEchoErrOkOut);

const bresEchoBadTagsOut = e.octo_alloc(24n);
e.wasm_bres_echo(bresEchoBadTagsOut, 3n, 6n, 8n);
checkBuiltinEnum("bres_bad_tags", bresEchoBadTagsOut, 1, 1, 8);
e.octo_free(bresEchoBadTagsOut);

const bresMakeOkOut = e.octo_alloc(24n);
e.wasm_bres_make(bresMakeOkOut, 0n);
checkBuiltinEnum("bres_make_ok", bresMakeOkOut, 0, 0, 6);
e.octo_free(bresMakeOkOut);

const bresMakeErrOut = e.octo_alloc(24n);
e.wasm_bres_make(bresMakeErrOut, 1n);
checkBuiltinEnum("bres_make_err", bresMakeErrOut, 1, 1, 8);
e.octo_free(bresMakeErrOut);

const boptRowsEchoOut = e.octo_alloc(16n);
const boptRowsEchoIn = allocT2MonoRows([
  [0, 0, 5],
  [0, 1, 2],
  [4, 0, 9],
  [0, 7, 3],
]);
e.wasm_bopt_rows_echo(boptRowsEchoOut, boptRowsEchoIn.ptr, BigInt(boptRowsEchoIn.len));
const boptRowsEchoList = readCList(boptRowsEchoOut);
const boptRowsEchoRendered = renderT2MonoRows(boptRowsEchoList);
check(
  boptRowsEchoRendered === "4:0:[0,5];0:[1,1];1:[0,0];0:[1,1]",
  `builtin opt rows echo ${boptRowsEchoRendered}`,
);
console.log(`wasm_bopt_rows_echo=${boptRowsEchoRendered}`);
if (boptRowsEchoList.ptr) e.octo_free(boptRowsEchoList.ptr);
e.octo_free(boptRowsEchoOut);

for (const [which, expected] of [[0, "2:0:[0,9];1:[0,0]"], [1, "1:0:[1,1]"], [2, "0:"]]) {
  const out = e.octo_alloc(16n);
  e.wasm_bopt_rows_make(out, BigInt(which));
  const list = readCList(out);
  const rendered = renderT2MonoRows(list);
  check(rendered === expected, `builtin opt rows make ${which} ${rendered}`);
  console.log(`wasm_bopt_rows_make_${which}=${rendered}`);
  if (list.ptr) e.octo_free(list.ptr);
  e.octo_free(out);
}

const bresRowsEchoOut = e.octo_alloc(16n);
const bresRowsEchoIn = allocT2MonoRows([
  [0, 0, 4],
  [0, 1, 9],
  [1, 0, 5],
  [1, 3, 0],
]);
e.wasm_bres_rows_echo(bresRowsEchoOut, bresRowsEchoIn.ptr, BigInt(bresRowsEchoIn.len));
const bresRowsEchoList = readCList(bresRowsEchoOut);
const bresRowsEchoRendered = renderT2MonoRows(bresRowsEchoList);
check(
  bresRowsEchoRendered === "4:0:[0,4];0:[1,0];1:[0,1];1:[1,0]",
  `builtin res rows echo ${bresRowsEchoRendered}`,
);
console.log(`wasm_bres_rows_echo=${bresRowsEchoRendered}`);
if (bresRowsEchoList.ptr) e.octo_free(bresRowsEchoList.ptr);
e.octo_free(bresRowsEchoOut);

for (const [which, expected] of [[0, "2:0:[0,6];1:[1,0]"], [1, "2:1:[0,1];0:[1,0]"], [2, "0:"]]) {
  const out = e.octo_alloc(16n);
  e.wasm_bres_rows_make(out, BigInt(which));
  const list = readCList(out);
  const rendered = renderT2MonoRows(list);
  check(rendered === expected, `builtin res rows make ${which} ${rendered}`);
  console.log(`wasm_bres_rows_make_${which}=${rendered}`);
  if (list.ptr) e.octo_free(list.ptr);
  e.octo_free(out);
}

const enumOptRowsEchoOut = e.octo_alloc(16n);
const enumOptRowsEchoIn = allocT2MonoRows([
  [0, 1, 5],
  [0, 2, 7],
  [9, 2, 7],
  [0, 42, 7],
]);
e.wasm_enum_opt_rows_echo(enumOptRowsEchoOut, enumOptRowsEchoIn.ptr, BigInt(enumOptRowsEchoIn.len));
const enumOptRowsEchoList = readCList(enumOptRowsEchoOut);
const enumOptRowsEchoRendered = renderT2MonoRows(enumOptRowsEchoList);
check(
  enumOptRowsEchoRendered === "4:0:[1,5];0:[2,1];1:[0,0];0:[2,1]",
  `enum opt rows echo ${enumOptRowsEchoRendered}`,
);
console.log(`wasm_enum_opt_rows_echo=${enumOptRowsEchoRendered}`);
if (enumOptRowsEchoList.ptr) e.octo_free(enumOptRowsEchoList.ptr);
e.octo_free(enumOptRowsEchoOut);

const enumOptRowsMakeOut = e.octo_alloc(16n);
e.wasm_enum_opt_rows_make(enumOptRowsMakeOut);
const enumOptRowsMakeList = readCList(enumOptRowsMakeOut);
const enumOptRowsMakeRendered = renderT2MonoRows(enumOptRowsMakeList);
check(
  enumOptRowsMakeRendered === "2:0:[2,1];1:[0,0]",
  `enum opt rows make ${enumOptRowsMakeRendered}`,
);
console.log(`wasm_enum_opt_rows_make=${enumOptRowsMakeRendered}`);
if (enumOptRowsMakeList.ptr) e.octo_free(enumOptRowsMakeList.ptr);
e.octo_free(enumOptRowsMakeOut);

const enumResRowsEchoOut = e.octo_alloc(16n);
const enumResRowsEchoIn = allocT2MonoRows([
  [0, 1, 4],
  [5, 1, 9],
  [0, 9, 1],
]);
e.wasm_enum_res_rows_echo(enumResRowsEchoOut, enumResRowsEchoIn.ptr, BigInt(enumResRowsEchoIn.len));
const enumResRowsEchoList = readCList(enumResRowsEchoOut);
const enumResRowsEchoRendered = renderT2MonoRows(enumResRowsEchoList);
check(
  enumResRowsEchoRendered === "3:0:[1,4];1:[1,0];0:[2,1]",
  `enum res rows echo ${enumResRowsEchoRendered}`,
);
console.log(`wasm_enum_res_rows_echo=${enumResRowsEchoRendered}`);
if (enumResRowsEchoList.ptr) e.octo_free(enumResRowsEchoList.ptr);
e.octo_free(enumResRowsEchoOut);

const enumResRowsMakeOut = e.octo_alloc(16n);
e.wasm_enum_res_rows_make(enumResRowsMakeOut);
const enumResRowsMakeList = readCList(enumResRowsMakeOut);
const enumResRowsMakeRendered = renderT2MonoRows(enumResRowsMakeList);
check(
  enumResRowsMakeRendered === "2:0:[1,5];1:[1,0]",
  `enum res rows make ${enumResRowsMakeRendered}`,
);
console.log(`wasm_enum_res_rows_make=${enumResRowsMakeRendered}`);
if (enumResRowsMakeList.ptr) e.octo_free(enumResRowsMakeList.ptr);
e.octo_free(enumResRowsMakeOut);

// Mixed scalar/string Result C ABI values (D359).
function readMixedText(out) {
  const row = readCMono(out);
  const text = row.b === 0
    ? ""
    : decoder.decode(new Uint8Array(e.memory.buffer, row.a, row.b));
  return { ...row, text };
}

const mixIsEchoOkOut = e.octo_alloc(24n);
e.wasm_resmix_is_echo(mixIsEchoOkOut, 0n, 7n, 99n);
const mixIsEchoOk = readCMono(mixIsEchoOkOut);
check(
  mixIsEchoOk.tag === 0 && mixIsEchoOk.a === 7 && mixIsEchoOk.b === 0,
  `resmix is echo ok ${mixIsEchoOk.tag}:${mixIsEchoOk.a},${mixIsEchoOk.b}`,
);
console.log(
  `wasm_resmix_is_echo_ok=${mixIsEchoOk.tag}:${mixIsEchoOk.a},${mixIsEchoOk.b}`,
);
e.octo_free(mixIsEchoOkOut);

const mixIsEchoErrOut = e.octo_alloc(24n);
const mixIsEchoIn = allocString("oops");
e.wasm_resmix_is_echo(
  mixIsEchoErrOut,
  5n,
  BigInt(mixIsEchoIn.ptr),
  BigInt(mixIsEchoIn.len),
);
const mixIsEchoErr = readMixedText(mixIsEchoErrOut);
check(
  mixIsEchoErr.tag === 1 && mixIsEchoErr.text === "oops" && mixIsEchoErr.b === 4,
  `resmix is echo err ${mixIsEchoErr.tag}:${mixIsEchoErr.text}`,
);
console.log(`wasm_resmix_is_echo_err=${mixIsEchoErr.tag}:${mixIsEchoErr.text}`);
e.octo_free(mixIsEchoErr.a);
e.octo_free(mixIsEchoErrOut);

const mixIsMakeOkOut = e.octo_alloc(24n);
e.wasm_resmix_is_make(mixIsMakeOkOut, 0n);
const mixIsMakeOk = readCMono(mixIsMakeOkOut);
check(
  mixIsMakeOk.tag === 0 && mixIsMakeOk.a === 42 && mixIsMakeOk.b === 0,
  `resmix is make ok ${mixIsMakeOk.tag}:${mixIsMakeOk.a},${mixIsMakeOk.b}`,
);
console.log(
  `wasm_resmix_is_make_ok=${mixIsMakeOk.tag}:${mixIsMakeOk.a},${mixIsMakeOk.b}`,
);
e.octo_free(mixIsMakeOkOut);

const mixIsMakeErrOut = e.octo_alloc(24n);
e.wasm_resmix_is_make(mixIsMakeErrOut, 1n);
const mixIsMakeErr = readMixedText(mixIsMakeErrOut);
check(
  mixIsMakeErr.tag === 1 && mixIsMakeErr.text === "bad!",
  `resmix is make err ${mixIsMakeErr.tag}:${mixIsMakeErr.text}`,
);
console.log(`wasm_resmix_is_make_err=${mixIsMakeErr.tag}:${mixIsMakeErr.text}`);
e.octo_free(mixIsMakeErr.a);
e.octo_free(mixIsMakeErrOut);

const mixBsTrueOut = e.octo_alloc(24n);
e.wasm_resmix_bs_flip(mixBsTrueOut, 0n, 5n, 77n);
const mixBsTrue = readMixedText(mixBsTrueOut);
check(
  mixBsTrue.tag === 1 && mixBsTrue.text === "yes",
  `resmix bs true ${mixBsTrue.tag}:${mixBsTrue.text}`,
);
console.log(`wasm_resmix_bs_true=${mixBsTrue.tag}:${mixBsTrue.text}`);
e.octo_free(mixBsTrue.a);
e.octo_free(mixBsTrueOut);

const mixBsFalseOut = e.octo_alloc(24n);
e.wasm_resmix_bs_flip(mixBsFalseOut, 0n, 0n, 77n);
const mixBsFalse = readMixedText(mixBsFalseOut);
check(
  mixBsFalse.tag === 1 && mixBsFalse.text === "no",
  `resmix bs false ${mixBsFalse.tag}:${mixBsFalse.text}`,
);
console.log(`wasm_resmix_bs_false=${mixBsFalse.tag}:${mixBsFalse.text}`);
e.octo_free(mixBsFalse.a);
e.octo_free(mixBsFalseOut);

const mixBsErrOut = e.octo_alloc(24n);
const mixBsErrIn = allocString("xyz");
e.wasm_resmix_bs_flip(
  mixBsErrOut,
  2n,
  BigInt(mixBsErrIn.ptr),
  BigInt(mixBsErrIn.len),
);
const mixBsErr = readCMono(mixBsErrOut);
check(
  mixBsErr.tag === 0 && mixBsErr.a === 1 && mixBsErr.b === 0,
  `resmix bs err ${mixBsErr.tag}:${mixBsErr.a},${mixBsErr.b}`,
);
console.log(`wasm_resmix_bs_err=${mixBsErr.tag}:${mixBsErr.a},${mixBsErr.b}`);
e.octo_free(mixBsErrOut);

const mixBsEmptyOut = e.octo_alloc(24n);
const mixBsEmptyIn = allocString("");
e.wasm_resmix_bs_flip(
  mixBsEmptyOut,
  2n,
  BigInt(mixBsEmptyIn.ptr),
  0n,
);
const mixBsEmpty = readCMono(mixBsEmptyOut);
check(
  mixBsEmpty.tag === 0 && mixBsEmpty.a === 0 && mixBsEmpty.b === 0,
  `resmix bs empty ${mixBsEmpty.tag}:${mixBsEmpty.a},${mixBsEmpty.b}`,
);
console.log(`wasm_resmix_bs_empty=${mixBsEmpty.tag}:${mixBsEmpty.a},${mixBsEmpty.b}`);
e.octo_free(mixBsEmptyOut);

const mixSbMakeOkOut = e.octo_alloc(24n);
e.wasm_resmix_sb_make(mixSbMakeOkOut, 0n);
const mixSbMakeOk = readMixedText(mixSbMakeOkOut);
check(
  mixSbMakeOk.tag === 0 && mixSbMakeOk.text === "made",
  `resmix sb make ok ${mixSbMakeOk.tag}:${mixSbMakeOk.text}`,
);
console.log(`wasm_resmix_sb_make_ok=${mixSbMakeOk.tag}:${mixSbMakeOk.text}`);
e.octo_free(mixSbMakeOk.a);
e.octo_free(mixSbMakeOkOut);

const mixSbMakeErrOut = e.octo_alloc(24n);
e.wasm_resmix_sb_make(mixSbMakeErrOut, 1n);
const mixSbMakeErr = readCMono(mixSbMakeErrOut);
check(
  mixSbMakeErr.tag === 1 && mixSbMakeErr.a === 1 && mixSbMakeErr.b === 0,
  `resmix sb make err ${mixSbMakeErr.tag}:${mixSbMakeErr.a},${mixSbMakeErr.b}`,
);
console.log(
  `wasm_resmix_sb_make_err=${mixSbMakeErr.tag}:${mixSbMakeErr.a},${mixSbMakeErr.b}`,
);
e.octo_free(mixSbMakeErrOut);

const mixSiWrapOkOut = e.octo_alloc(24n);
const mixSiWrapOkIn = allocString("x");
e.wasm_resmix_si_wrap(
  mixSiWrapOkOut,
  0n,
  BigInt(mixSiWrapOkIn.ptr),
  BigInt(mixSiWrapOkIn.len),
);
const mixSiWrapOk = readMixedText(mixSiWrapOkOut);
check(
  mixSiWrapOk.tag === 0 && mixSiWrapOk.text === "<x>",
  `resmix si wrap ok ${mixSiWrapOk.tag}:${mixSiWrapOk.text}`,
);
console.log(`wasm_resmix_si_wrap_ok=${mixSiWrapOk.tag}:${mixSiWrapOk.text}`);
e.octo_free(mixSiWrapOk.a);
e.octo_free(mixSiWrapOkOut);

const mixSiWrapErrOut = e.octo_alloc(24n);
e.wasm_resmix_si_wrap(mixSiWrapErrOut, 8n, 4n, 99n);
const mixSiWrapErr = readCMono(mixSiWrapErrOut);
check(
  mixSiWrapErr.tag === 1 && mixSiWrapErr.a === 5 && mixSiWrapErr.b === 0,
  `resmix si wrap err ${mixSiWrapErr.tag}:${mixSiWrapErr.a},${mixSiWrapErr.b}`,
);
console.log(
  `wasm_resmix_si_wrap_err=${mixSiWrapErr.tag}:${mixSiWrapErr.a},${mixSiWrapErr.b}`,
);
e.octo_free(mixSiWrapErrOut);

// Mixed scalar/string Result C ABI list rows (D360).
function allocMixedRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 24));
  const view = new DataView(e.memory.buffer);
  rows.forEach((row, index) => {
    const base = ptr + index * 24;
    view.setBigInt64(base, BigInt(row.tag), true);
    view.setBigInt64(base + 8, BigInt(row.a), true);
    view.setBigInt64(base + 16, BigInt(row.b), true);
  });
  return { ptr, len: rows.length };
}

function readMixedRows(out) {
  const list = readCList(out);
  const rows = [];
  const view = new DataView(e.memory.buffer);
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 24;
    rows.push({
      tag: Number(view.getBigInt64(base, true)),
      a: Number(view.getBigInt64(base + 8, true)),
      b: Number(view.getBigInt64(base + 16, true)),
    });
  }
  return { ...list, rows };
}

function mixedRowText(row) {
  return row.b === 0
    ? ""
    : decoder.decode(new Uint8Array(e.memory.buffer, row.a, row.b));
}

const mixRowsIsOut = e.octo_alloc(16n);
const mixRowsIsStr = allocString("oops");
const mixRowsIsIn = allocMixedRows([
  { tag: 0, a: 7, b: 99 },
  { tag: 5, a: mixRowsIsStr.ptr, b: mixRowsIsStr.len },
  { tag: 0, a: -3, b: 55 },
]);
e.wasm_resmix_rows_is_echo(mixRowsIsOut, mixRowsIsIn.ptr, BigInt(mixRowsIsIn.len));
const mixRowsIsEcho = readMixedRows(mixRowsIsOut);
const mixRowsIsEchoText = mixRowsIsEcho.rows
  .map((row) =>
    row.tag === 0 ? `ok:${row.a},${row.b}` : `err:${row.tag}:${mixedRowText(row)}`,
  )
  .join(";");
check(
  mixRowsIsEchoText === "ok:7,0;err:1:oops;ok:-3,0",
  `resmix rows is echo ${mixRowsIsEchoText}`,
);
console.log(`wasm_resmix_rows_is_echo=${mixRowsIsEchoText}`);
e.octo_free(mixRowsIsEcho.rows[1].a);
e.octo_free(mixRowsIsEcho.ptr);
e.octo_free(mixRowsIsOut);

const mixRowsIsMakeOut = e.octo_alloc(16n);
e.wasm_resmix_rows_is_make(mixRowsIsMakeOut);
const mixRowsIsMake = readMixedRows(mixRowsIsMakeOut);
const mixRowsIsMakeText = mixRowsIsMake.rows
  .map((row) =>
    row.tag === 0 ? `ok:${row.a},${row.b}` : `err:${row.tag}:${mixedRowText(row)}`,
  )
  .join(";");
check(
  mixRowsIsMakeText === "ok:7,0;err:1:bad!",
  `resmix rows is make ${mixRowsIsMakeText}`,
);
console.log(`wasm_resmix_rows_is_make=${mixRowsIsMakeText}`);
e.octo_free(mixRowsIsMake.rows[1].a);
e.octo_free(mixRowsIsMake.ptr);
e.octo_free(mixRowsIsMakeOut);

const mixRowsSbOut = e.octo_alloc(16n);
const mixRowsSbStr = allocString("hi");
const mixRowsSbIn = allocMixedRows([
  { tag: 0, a: mixRowsSbStr.ptr, b: mixRowsSbStr.len },
  { tag: 8, a: 5, b: 77 },
]);
e.wasm_resmix_rows_sb_flip(mixRowsSbOut, mixRowsSbIn.ptr, BigInt(mixRowsSbIn.len));
const mixRowsSbFlip = readMixedRows(mixRowsSbOut);
const mixRowsSbText = mixRowsSbFlip.rows
  .map((row) =>
    row.tag === 0 ? `ok:${mixedRowText(row)}` : `err:${row.tag}:${row.a},${row.b}`,
  )
  .join(";");
check(
  mixRowsSbText === "ok:hi;err:1:1,0",
  `resmix rows sb flip ${mixRowsSbText}`,
);
console.log(`wasm_resmix_rows_sb_flip=${mixRowsSbText}`);
e.octo_free(mixRowsSbFlip.rows[0].a);
e.octo_free(mixRowsSbFlip.ptr);
e.octo_free(mixRowsSbOut);

const mixRowsSiMakeOut = e.octo_alloc(16n);
e.wasm_resmix_rows_si_make(mixRowsSiMakeOut);
const mixRowsSiMake = readMixedRows(mixRowsSiMakeOut);
const mixRowsSiText = mixRowsSiMake.rows
  .map((row) =>
    row.tag === 0 ? `ok:${mixedRowText(row)}` : `err:${row.tag}:${row.a},${row.b}`,
  )
  .join(";");
check(
  mixRowsSiText === "ok:lit;err:1:4,0",
  `resmix rows si make ${mixRowsSiText}`,
);
console.log(`wasm_resmix_rows_si_make=${mixRowsSiText}`);
e.octo_free(mixRowsSiMake.rows[0].a);
e.octo_free(mixRowsSiMake.ptr);
e.octo_free(mixRowsSiMakeOut);

// Option[Result[scalar, Str]] C ABI values and list rows (D366): 32-byte rows.
function allocOptResRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 32));
  rows.forEach((row, index) => {
    const base = ptr + index * 32;
    for (let field = 0; field < 4; field += 1) {
      dv().setBigInt64(base + field * 8, BigInt(row[field]), true);
    }
  });
  return { ptr, len: rows.length };
}

function readOptRes(out) {
  return [0, 8, 16, 24].map((offset) =>
    Number(dv().getBigInt64(Number(out) + offset, true)),
  );
}

function readOptResRows(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 32;
    rows.push(Array.from({ length: 4 }, (_, field) =>
      Number(dv().getBigInt64(base + field * 8, true)),
    ));
  }
  return { ...list, rows };
}

function optResRowText(row) {
  return row[3] === 0
    ? ""
    : decoder.decode(new Uint8Array(e.memory.buffer, row[2], row[3]));
}

const optresIsOkOut = e.octo_alloc(32n);
e.wasm_optresmix_is_echo(optresIsOkOut, 0n, 0n, 7n, 0n);
const optresIsOk = readOptRes(optresIsOkOut);
check(
  optresIsOk.join(",") === "0,0,7,0",
  `optresmix is echo ok ${optresIsOk}`,
);
console.log(`wasm_optresmix_is_echo_ok=${optresIsOk.join(",")}`);
e.octo_free(optresIsOkOut);

const optresIsErrOut = e.octo_alloc(32n);
const optresIsErrStr = allocString("oops");
e.wasm_optresmix_is_echo(
  optresIsErrOut,
  0n,
  1n,
  BigInt(optresIsErrStr.ptr),
  BigInt(optresIsErrStr.len),
);
const optresIsErr = readOptRes(optresIsErrOut);
const optresIsErrText = optResRowText(optresIsErr);
check(
  optresIsErr[0] === 0 && optresIsErr[1] === 1 && optresIsErr[3] === 4 &&
    optresIsErrText === "oops",
  `optresmix is echo err ${optresIsErr.join(",")}:${optresIsErrText}`,
);
console.log(
  `wasm_optresmix_is_echo_err=${optresIsErr[0]}:${optresIsErr[1]},${optresIsErrText},${optresIsErr[3]}`,
);
e.octo_free(optresIsErr[2]);
e.octo_free(optresIsErrOut);

const optresIsNoneOut = e.octo_alloc(32n);
e.wasm_optresmix_is_echo(optresIsNoneOut, 3n, 9n, 11n, 13n);
const optresIsNone = readOptRes(optresIsNoneOut);
check(
  optresIsNone.join(",") === "1,0,0,0",
  `optresmix is echo none ${optresIsNone}`,
);
console.log(`wasm_optresmix_is_echo_none=${optresIsNone.join(",")}`);
e.octo_free(optresIsNoneOut);

const optresBsOut = e.octo_alloc(32n);
e.wasm_optresmix_bs_echo(optresBsOut, 0n, 0n, 5n, 77n);
const optresBsRaw = readOptRes(optresBsOut);
check(
  optresBsRaw.join(",") === "0,0,1,0",
  `optresmix bs echo ${optresBsRaw}`,
);
console.log(`wasm_optresmix_bs_echo=${optresBsRaw.join(",")}`);
e.octo_free(optresBsOut);

const optresBsNoneOut = e.octo_alloc(32n);
e.wasm_optresmix_bs_echo(optresBsNoneOut, 3n, 9n, 11n, 13n);
const optresBsNone = readOptRes(optresBsNoneOut);
check(
  optresBsNone.join(",") === "1,0,0,0",
  `optresmix bs none ${optresBsNone}`,
);
console.log(`wasm_optresmix_bs_none=${optresBsNone.join(",")}`);
e.octo_free(optresBsNoneOut);

const optresSbOkOut = e.octo_alloc(32n);
e.wasm_optresmix_sb_make(optresSbOkOut, 0n);
const optresSbOk = readOptRes(optresSbOkOut);
const optresSbOkText = optResRowText(optresSbOk);
check(
  optresSbOk[0] === 0 && optresSbOk[1] === 0 && optresSbOk[3] === 4 &&
    optresSbOkText === "made",
  `optresmix sb make ok ${optresSbOk.join(",")}:${optresSbOkText}`,
);
console.log(
  `wasm_optresmix_sb_make_ok=${optresSbOk[0]}:${optresSbOk[1]},${optresSbOkText},${optresSbOk[3]}`,
);
e.octo_free(optresSbOk[2]);
e.octo_free(optresSbOkOut);

const optresSbErrOut = e.octo_alloc(32n);
e.wasm_optresmix_sb_make(optresSbErrOut, 1n);
const optresSbErr = readOptRes(optresSbErrOut);
check(
  optresSbErr.join(",") === "0,1,1,0",
  `optresmix sb make err ${optresSbErr}`,
);
console.log(`wasm_optresmix_sb_make_err=${optresSbErr.join(",")}`);
e.octo_free(optresSbErrOut);

const optresSbNoneOut = e.octo_alloc(32n);
e.wasm_optresmix_sb_make(optresSbNoneOut, 2n);
const optresSbNone = readOptRes(optresSbNoneOut);
check(
  optresSbNone.join(",") === "1,0,0,0",
  `optresmix sb make none ${optresSbNone}`,
);
console.log(`wasm_optresmix_sb_make_none=${optresSbNone.join(",")}`);
e.octo_free(optresSbNoneOut);

const optresRowsIsOut = e.octo_alloc(16n);
const optresRowsIsStr = allocString("oops");
const optresRowsIsIn = allocOptResRows([
  [0, 0, 7, 0],
  [0, 1, optresRowsIsStr.ptr, optresRowsIsStr.len],
  [3, 9, 11, 13],
]);
e.wasm_optresmix_rows_is_echo(
  optresRowsIsOut,
  optresRowsIsIn.ptr,
  BigInt(optresRowsIsIn.len),
);
const optresRowsIsEcho = readOptResRows(optresRowsIsOut);
const optresRowsIsText = optresRowsIsEcho.rows
  .map((row) =>
    row[0] === 1
      ? `none:${row.slice(1).join(",")}`
      : row[1] === 0
      ? `ok:${row[2]},${row[3]}`
      : `err:${row[1]}:${optResRowText(row)}`,
  )
  .join(";");
check(
  optresRowsIsText === "ok:7,0;err:1:oops;none:0,0,0",
  `optresmix rows is echo ${optresRowsIsText}`,
);
console.log(`wasm_optresmix_rows_is_echo=${optresRowsIsText}`);
e.octo_free(optresRowsIsEcho.rows[1][2]);
e.octo_free(optresRowsIsEcho.ptr);
e.octo_free(optresRowsIsOut);

const optresRowsIsMakeOut = e.octo_alloc(16n);
e.wasm_optresmix_rows_is_make(optresRowsIsMakeOut);
const optresRowsIsMake = readOptResRows(optresRowsIsMakeOut);
const optresRowsIsMakeText = optresRowsIsMake.rows
  .map((row) =>
    row[0] === 1
      ? `none:${row.slice(1).join(",")}`
      : row[1] === 0
      ? `ok:${row[2]},${row[3]}`
      : `err:${row[1]}:${optResRowText(row)}`,
  )
  .join(";");
check(
  optresRowsIsMakeText === "ok:7,0;err:1:bad!",
  `optresmix rows is make ${optresRowsIsMakeText}`,
);
console.log(`wasm_optresmix_rows_is_make=${optresRowsIsMakeText}`);
e.octo_free(optresRowsIsMake.rows[1][2]);
e.octo_free(optresRowsIsMake.ptr);
e.octo_free(optresRowsIsMakeOut);

const optresRowsSiMakeOut = e.octo_alloc(16n);
e.wasm_optresmix_rows_si_make(optresRowsSiMakeOut);
const optresRowsSiMake = readOptResRows(optresRowsSiMakeOut);
const optresRowsSiMakeText = optresRowsSiMake.rows
  .map((row) =>
    row[0] === 1
      ? `none:${row.slice(1).join(",")}`
      : row[1] === 0
      ? `ok:${optResRowText(row)}`
      : `err:${row[1]}:${row[2]},${row[3]}`,
  )
  .join(";");
check(
  optresRowsSiMakeText === "ok:lit;err:1:4,0;none:0,0,0",
  `optresmix rows si make ${optresRowsSiMakeText}`,
);
console.log(`wasm_optresmix_rows_si_make=${optresRowsSiMakeText}`);
e.octo_free(optresRowsSiMake.rows[0][2]);
e.octo_free(optresRowsSiMake.ptr);
e.octo_free(optresRowsSiMakeOut);

// Option[Result[Str, Str]] C ABI values and list rows (D367): 32-byte rows
// with wasm32 layout {i64 outer tag, i64 inner tag, i32 ptr + pad, i64 len}.
function allocOptStrResRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 32));
  rows.forEach((row, index) => {
    const base = ptr + index * 32;
    dv().setBigInt64(base, BigInt(row[0]), true);
    dv().setBigInt64(base + 8, BigInt(row[1]), true);
    dv().setInt32(base + 16, row[2], true);
    dv().setBigInt64(base + 24, BigInt(row[3]), true);
  });
  return { ptr, len: rows.length };
}

function readOptStrRes(out) {
  const base = Number(out);
  return [
    Number(dv().getBigInt64(base, true)),
    Number(dv().getBigInt64(base + 8, true)),
    dv().getInt32(base + 16, true),
    Number(dv().getBigInt64(base + 24, true)),
  ];
}

function readOptStrResRows(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 32;
    rows.push([
      Number(dv().getBigInt64(base, true)),
      Number(dv().getBigInt64(base + 8, true)),
      dv().getInt32(base + 16, true),
      Number(dv().getBigInt64(base + 24, true)),
    ]);
  }
  return { ...list, rows };
}

function showOptResStr(row) {
  if (row[0] !== 0) {
    return `none:${row.slice(1).join(",")}`;
  }
  return row[1] === 0
    ? `ok:${optResRowText(row)}`
    : `err:${row[1]}:${optResRowText(row)}`;
}

const optresStrOkOut = e.octo_alloc(32n);
const optresStrOkStr = allocString("hi");
e.wasm_optresstr_echo(
  optresStrOkOut,
  0n,
  0n,
  optresStrOkStr.ptr,
  BigInt(optresStrOkStr.len),
);
const optresStrOk = readOptStrRes(optresStrOkOut);
const optresStrOkText = optResRowText(optresStrOk);
check(
  optresStrOk[0] === 0 && optresStrOk[1] === 0 && optresStrOk[3] === 2 &&
    optresStrOkText === "hi",
  `optresstr echo ok ${optresStrOk.join(",")}:${optresStrOkText}`,
);
console.log(
  `wasm_optresstr_echo_ok=${optresStrOk[0]}:${optresStrOk[1]},${optresStrOkText},${optresStrOk[3]}`,
);
e.octo_free(optresStrOk[2]);
e.octo_free(optresStrOkOut);

const optresStrErrOut = e.octo_alloc(32n);
const optresStrErrStr = allocString("oops");
e.wasm_optresstr_echo(
  optresStrErrOut,
  0n,
  5n,
  optresStrErrStr.ptr,
  BigInt(optresStrErrStr.len),
);
const optresStrErr = readOptStrRes(optresStrErrOut);
const optresStrErrText = optResRowText(optresStrErr);
check(
  optresStrErr[0] === 0 && optresStrErr[1] === 1 && optresStrErr[3] === 4 &&
    optresStrErrText === "oops",
  `optresstr echo err ${optresStrErr.join(",")}:${optresStrErrText}`,
);
console.log(
  `wasm_optresstr_echo_err=${optresStrErr[0]}:${optresStrErr[1]},${optresStrErrText},${optresStrErr[3]}`,
);
e.octo_free(optresStrErr[2]);
e.octo_free(optresStrErrOut);

const optresStrNoneOut = e.octo_alloc(32n);
e.wasm_optresstr_echo(optresStrNoneOut, 3n, 9n, 11, 13n);
const optresStrNone = readOptStrRes(optresStrNoneOut);
check(
  optresStrNone.join(",") === "1,0,0,0",
  `optresstr echo none ${optresStrNone}`,
);
console.log(`wasm_optresstr_echo_none=${optresStrNone.join(",")}`);
e.octo_free(optresStrNoneOut);

const optresStrMake0Out = e.octo_alloc(32n);
e.wasm_optresstr_make(optresStrMake0Out, 0n);
const optresStrMake0 = readOptStrRes(optresStrMake0Out);
const optresStrMake0Text = optResRowText(optresStrMake0);
check(
  optresStrMake0[0] === 0 && optresStrMake0[1] === 0 &&
    optresStrMake0[3] === 5 && optresStrMake0Text === "made!",
  `optresstr make0 ${optresStrMake0.join(",")}:${optresStrMake0Text}`,
);
console.log(
  `wasm_optresstr_make0=${optresStrMake0[0]}:${optresStrMake0[1]},${optresStrMake0Text},${optresStrMake0[3]}`,
);
e.octo_free(optresStrMake0[2]);
e.octo_free(optresStrMake0Out);

const optresStrMake1Out = e.octo_alloc(32n);
e.wasm_optresstr_make(optresStrMake1Out, 1n);
const optresStrMake1 = readOptStrRes(optresStrMake1Out);
const optresStrMake1Text = optResRowText(optresStrMake1);
check(
  optresStrMake1[0] === 0 && optresStrMake1[1] === 1 &&
    optresStrMake1[3] === 4 && optresStrMake1Text === "bad?",
  `optresstr make1 ${optresStrMake1.join(",")}:${optresStrMake1Text}`,
);
console.log(
  `wasm_optresstr_make1=${optresStrMake1[0]}:${optresStrMake1[1]},${optresStrMake1Text},${optresStrMake1[3]}`,
);
e.octo_free(optresStrMake1[2]);
e.octo_free(optresStrMake1Out);

const optresStrMake2Out = e.octo_alloc(32n);
e.wasm_optresstr_make(optresStrMake2Out, 2n);
const optresStrMake2 = readOptStrRes(optresStrMake2Out);
check(
  optresStrMake2.join(",") === "1,0,0,0",
  `optresstr make2 ${optresStrMake2}`,
);
console.log(`wasm_optresstr_make2=${optresStrMake2.join(",")}`);
e.octo_free(optresStrMake2Out);

const optresStrWrapOkOut = e.octo_alloc(32n);
const optresStrWrapOkStr = allocString("x");
e.wasm_optresstr_wrap(
  optresStrWrapOkOut,
  0n,
  0n,
  optresStrWrapOkStr.ptr,
  BigInt(optresStrWrapOkStr.len),
);
const optresStrWrapOk = readOptStrRes(optresStrWrapOkOut);
const optresStrWrapOkText = optResRowText(optresStrWrapOk);
check(
  optresStrWrapOk[0] === 0 && optresStrWrapOk[1] === 0 && optresStrWrapOkText === "<x>",
  `optresstr wrap ok ${optresStrWrapOk.join(",")}:${optresStrWrapOkText}`,
);
console.log(`wasm_optresstr_wrap_ok=${optresStrWrapOkText}`);
e.octo_free(optresStrWrapOk[2]);
e.octo_free(optresStrWrapOkOut);

const optresStrWrapErrOut = e.octo_alloc(32n);
const optresStrWrapErrStr = allocString("y");
e.wasm_optresstr_wrap(
  optresStrWrapErrOut,
  0n,
  1n,
  optresStrWrapErrStr.ptr,
  BigInt(optresStrWrapErrStr.len),
);
const optresStrWrapErr = readOptStrRes(optresStrWrapErrOut);
const optresStrWrapErrText = optResRowText(optresStrWrapErr);
check(
  optresStrWrapErr[0] === 0 && optresStrWrapErr[1] === 1 &&
    optresStrWrapErrText === "y?",
  `optresstr wrap err ${optresStrWrapErr.join(",")}:${optresStrWrapErrText}`,
);
console.log(`wasm_optresstr_wrap_err=${optresStrWrapErrText}`);
e.octo_free(optresStrWrapErr[2]);
e.octo_free(optresStrWrapErrOut);

const optresStrWrapNoneOut = e.octo_alloc(32n);
e.wasm_optresstr_wrap(optresStrWrapNoneOut, 3n, 9n, 11, 13n);
const optresStrWrapNone = readOptStrRes(optresStrWrapNoneOut);
check(
  optresStrWrapNone.join(",") === "1,0,0,0",
  `optresstr wrap none ${optresStrWrapNone}`,
);
console.log(`wasm_optresstr_wrap_none=${optresStrWrapNone.join(",")}`);
e.octo_free(optresStrWrapNoneOut);

const optresStrRowsEchoOut = e.octo_alloc(16n);
const optresStrRowsEchoStr = allocString("oops");
const optresStrRowsEchoIn = allocOptStrResRows([
  [0, 0, optresStrRowsEchoStr.ptr, optresStrRowsEchoStr.len],
  [0, 1, 0, 0],
  [3, 9, 11, 13],
]);
e.wasm_optresstr_rows_echo(
  optresStrRowsEchoOut,
  optresStrRowsEchoIn.ptr,
  BigInt(optresStrRowsEchoIn.len),
);
const optresStrRowsEcho = readOptStrResRows(optresStrRowsEchoOut);
const optresStrRowsEchoText = optresStrRowsEcho.rows
  .map(showOptResStr)
  .join(";");
check(
  optresStrRowsEchoText === "ok:oops;err:1:;none:0,0,0",
  `optresstr rows echo ${optresStrRowsEchoText}`,
);
console.log(`wasm_optresstr_rows_echo=${optresStrRowsEchoText}`);
e.octo_free(optresStrRowsEcho.rows[0][2]);
e.octo_free(optresStrRowsEcho.ptr);
e.octo_free(optresStrRowsEchoOut);

const optresStrRowsMake0Out = e.octo_alloc(16n);
e.wasm_optresstr_rows_make(optresStrRowsMake0Out, 0n);
const optresStrRowsMake0 = readOptStrResRows(optresStrRowsMake0Out);
const optresStrRowsMake0Text = optresStrRowsMake0.rows
  .map(showOptResStr)
  .join(";");
check(
  optresStrRowsMake0Text === "ok:ab;err:1:cd;none:0,0,0",
  `optresstr rows make0 ${optresStrRowsMake0Text}`,
);
console.log(`wasm_optresstr_rows_make0=${optresStrRowsMake0Text}`);
e.octo_free(optresStrRowsMake0.rows[0][2]);
e.octo_free(optresStrRowsMake0.rows[1][2]);
e.octo_free(optresStrRowsMake0.ptr);
e.octo_free(optresStrRowsMake0Out);

const optresStrRowsMake1Out = e.octo_alloc(16n);
e.wasm_optresstr_rows_make(optresStrRowsMake1Out, 1n);
const optresStrRowsMake1 = readOptStrResRows(optresStrRowsMake1Out);
check(
  optresStrRowsMake1.len === 0,
  `optresstr rows make1 ${optresStrRowsMake1.len}`,
);
console.log(`wasm_optresstr_rows_make1=${optresStrRowsMake1.len}`);
if (optresStrRowsMake1.ptr !== 0) e.octo_free(optresStrRowsMake1.ptr);
e.octo_free(optresStrRowsMake1Out);

const optresStrRowsMake2Out = e.octo_alloc(16n);
e.wasm_optresstr_rows_make(optresStrRowsMake2Out, 2n);
const optresStrRowsMake2 = readOptStrResRows(optresStrRowsMake2Out);
const optresStrRowsMake2Text = optresStrRowsMake2.rows
  .map(showOptResStr)
  .join(";");
check(
  optresStrRowsMake2Text === "none:0,0,0",
  `optresstr rows make2 ${optresStrRowsMake2Text}`,
);
console.log(`wasm_optresstr_rows_make2=${optresStrRowsMake2Text}`);
e.octo_free(optresStrRowsMake2.ptr);
e.octo_free(optresStrRowsMake2Out);

// Option[Option[Str]] C ABI values and list rows (D368): 32-byte rows
// with wasm32 layout {i64 outer tag, i64 inner tag, i32 ptr + pad, i64 len}.
function allocOptOptStrRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 32));
  rows.forEach((row, index) => {
    const base = ptr + index * 32;
    dv().setBigInt64(base, BigInt(row[0]), true);
    dv().setBigInt64(base + 8, BigInt(row[1]), true);
    dv().setInt32(base + 16, row[2], true);
    dv().setBigInt64(base + 24, BigInt(row[3]), true);
  });
  return { ptr, len: rows.length };
}

function readOptOptStr(out) {
  const base = Number(out);
  return [
    Number(dv().getBigInt64(base, true)),
    Number(dv().getBigInt64(base + 8, true)),
    dv().getInt32(base + 16, true),
    Number(dv().getBigInt64(base + 24, true)),
  ];
}

function readOptOptStrRows(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 32;
    rows.push([
      Number(dv().getBigInt64(base, true)),
      Number(dv().getBigInt64(base + 8, true)),
      dv().getInt32(base + 16, true),
      Number(dv().getBigInt64(base + 24, true)),
    ]);
  }
  return { ...list, rows };
}

function showOptOptStr(row) {
  if (row[0] !== 0) return `none:${row.slice(1).join(",")}`;
  if (row[1] !== 0) return `some_none:${row.slice(1).join(",")}`;
  return `some:${optResRowText(row)}`;
}

const optOptStrEchoSomeOut = e.octo_alloc(32n);
const optOptStrEchoSomeStr = allocString("hi");
e.wasm_optoptstr_echo(
  optOptStrEchoSomeOut,
  0n,
  0n,
  optOptStrEchoSomeStr.ptr,
  BigInt(optOptStrEchoSomeStr.len),
);
const optOptStrEchoSome = readOptOptStr(optOptStrEchoSomeOut);
const optOptStrEchoSomeText = showOptOptStr(optOptStrEchoSome);
check(
  optOptStrEchoSomeText === "some:hi" && optOptStrEchoSome[3] === 2,
  `optoptstr echo some ${optOptStrEchoSome.join(",")}:${optOptStrEchoSomeText}`,
);
console.log(
  `wasm_optoptstr_echo_some=${optOptStrEchoSome[0]}:${optOptStrEchoSome[1]},${optOptStrEchoSomeText},${optOptStrEchoSome[3]}`,
);
e.octo_free(optOptStrEchoSome[2]);
e.octo_free(optOptStrEchoSomeOut);

const optOptStrEchoInnerNoneOut = e.octo_alloc(32n);
e.wasm_optoptstr_echo(optOptStrEchoInnerNoneOut, 0n, 1n, 0, 0n);
const optOptStrEchoInnerNone = readOptOptStr(optOptStrEchoInnerNoneOut);
const optOptStrEchoInnerNoneText = showOptOptStr(optOptStrEchoInnerNone);
check(
  optOptStrEchoInnerNoneText === "some_none:1,0,0",
  `optoptstr echo inner none ${optOptStrEchoInnerNone.join(",")}:${optOptStrEchoInnerNoneText}`,
);
console.log(
  `wasm_optoptstr_echo_inner_none=${optOptStrEchoInnerNone.join(",")}`,
);
e.octo_free(optOptStrEchoInnerNoneOut);

const optOptStrEchoNoneOut = e.octo_alloc(32n);
e.wasm_optoptstr_echo(optOptStrEchoNoneOut, 3n, 9n, 11, 13n);
const optOptStrEchoNone = readOptOptStr(optOptStrEchoNoneOut);
check(
  optOptStrEchoNone.join(",") === "1,0,0,0",
  `optoptstr echo none ${optOptStrEchoNone}`,
);
console.log(`wasm_optoptstr_echo_none=${optOptStrEchoNone.join(",")}`);
e.octo_free(optOptStrEchoNoneOut);

const optOptStrMake0Out = e.octo_alloc(32n);
e.wasm_optoptstr_make(optOptStrMake0Out, 0n);
const optOptStrMake0 = readOptOptStr(optOptStrMake0Out);
const optOptStrMake0Text = showOptOptStr(optOptStrMake0);
check(
  optOptStrMake0Text === "some:made!" && optOptStrMake0[3] === 5,
  `optoptstr make0 ${optOptStrMake0.join(",")}:${optOptStrMake0Text}`,
);
console.log(
  `wasm_optoptstr_make0=${optOptStrMake0[0]}:${optOptStrMake0[1]},${optOptStrMake0Text},${optOptStrMake0[3]}`,
);
e.octo_free(optOptStrMake0[2]);
e.octo_free(optOptStrMake0Out);

const optOptStrMake1Out = e.octo_alloc(32n);
e.wasm_optoptstr_make(optOptStrMake1Out, 1n);
const optOptStrMake1 = readOptOptStr(optOptStrMake1Out);
const optOptStrMake1Text = showOptOptStr(optOptStrMake1);
check(
  optOptStrMake1Text === "some_none:1,0,0",
  `optoptstr make1 ${optOptStrMake1.join(",")}:${optOptStrMake1Text}`,
);
console.log(`wasm_optoptstr_make1=${optOptStrMake1Text}`);
e.octo_free(optOptStrMake1Out);

const optOptStrMake2Out = e.octo_alloc(32n);
e.wasm_optoptstr_make(optOptStrMake2Out, 2n);
const optOptStrMake2 = readOptOptStr(optOptStrMake2Out);
check(
  optOptStrMake2.join(",") === "1,0,0,0",
  `optoptstr make2 ${optOptStrMake2}`,
);
console.log(`wasm_optoptstr_make2=${optOptStrMake2.join(",")}`);
e.octo_free(optOptStrMake2Out);

const optOptStrWrapSomeOut = e.octo_alloc(32n);
const optOptStrWrapSomeStr = allocString("x");
e.wasm_optoptstr_wrap(
  optOptStrWrapSomeOut,
  0n,
  0n,
  optOptStrWrapSomeStr.ptr,
  BigInt(optOptStrWrapSomeStr.len),
);
const optOptStrWrapSome = readOptOptStr(optOptStrWrapSomeOut);
const optOptStrWrapSomeText = showOptOptStr(optOptStrWrapSome);
check(
  optOptStrWrapSomeText === "some:<x>",
  `optoptstr wrap some ${optOptStrWrapSome.join(",")}:${optOptStrWrapSomeText}`,
);
console.log(`wasm_optoptstr_wrap_some=${optOptStrWrapSomeText}`);
e.octo_free(optOptStrWrapSome[2]);
e.octo_free(optOptStrWrapSomeOut);

const optOptStrWrapInnerNoneOut = e.octo_alloc(32n);
e.wasm_optoptstr_wrap(optOptStrWrapInnerNoneOut, 0n, 1n, 0, 0n);
const optOptStrWrapInnerNone = readOptOptStr(optOptStrWrapInnerNoneOut);
const optOptStrWrapInnerNoneText = showOptOptStr(optOptStrWrapInnerNone);
check(
  optOptStrWrapInnerNoneText === "some_none:1,0,0",
  `optoptstr wrap inner none ${optOptStrWrapInnerNone.join(",")}:${optOptStrWrapInnerNoneText}`,
);
console.log(
  `wasm_optoptstr_wrap_inner_none=${optOptStrWrapInnerNoneText}`,
);
e.octo_free(optOptStrWrapInnerNoneOut);

const optOptStrWrapNoneOut = e.octo_alloc(32n);
e.wasm_optoptstr_wrap(optOptStrWrapNoneOut, 3n, 9n, 11, 13n);
const optOptStrWrapNone = readOptOptStr(optOptStrWrapNoneOut);
check(
  optOptStrWrapNone.join(",") === "1,0,0,0",
  `optoptstr wrap none ${optOptStrWrapNone}`,
);
console.log(`wasm_optoptstr_wrap_none=${optOptStrWrapNone.join(",")}`);
e.octo_free(optOptStrWrapNoneOut);

const optOptStrRowsEchoOut = e.octo_alloc(16n);
const optOptStrRowsEchoStr = allocString("oops");
const optOptStrRowsEchoIn = allocOptOptStrRows([
  [0, 0, optOptStrRowsEchoStr.ptr, optOptStrRowsEchoStr.len],
  [0, 1, 0, 0],
  [3, 9, 11, 13],
]);
e.wasm_optoptstr_rows_echo(
  optOptStrRowsEchoOut,
  optOptStrRowsEchoIn.ptr,
  BigInt(optOptStrRowsEchoIn.len),
);
const optOptStrRowsEcho = readOptOptStrRows(optOptStrRowsEchoOut);
const optOptStrRowsEchoText = optOptStrRowsEcho.rows
  .map(showOptOptStr)
  .join(";");
check(
  optOptStrRowsEchoText === "some:oops;some_none:1,0,0;none:0,0,0",
  `optoptstr rows echo ${optOptStrRowsEchoText}`,
);
console.log(`wasm_optoptstr_rows_echo=${optOptStrRowsEchoText}`);
e.octo_free(optOptStrRowsEcho.rows[0][2]);
e.octo_free(optOptStrRowsEcho.ptr);
e.octo_free(optOptStrRowsEchoOut);

const optOptStrRowsMake0Out = e.octo_alloc(16n);
e.wasm_optoptstr_rows_make(optOptStrRowsMake0Out, 0n);
const optOptStrRowsMake0 = readOptOptStrRows(optOptStrRowsMake0Out);
const optOptStrRowsMake0Text = optOptStrRowsMake0.rows
  .map(showOptOptStr)
  .join(";");
check(
  optOptStrRowsMake0Text === "some:ab;some_none:1,0,0;none:0,0,0",
  `optoptstr rows make0 ${optOptStrRowsMake0Text}`,
);
console.log(`wasm_optoptstr_rows_make0=${optOptStrRowsMake0Text}`);
e.octo_free(optOptStrRowsMake0.rows[0][2]);
e.octo_free(optOptStrRowsMake0.ptr);
e.octo_free(optOptStrRowsMake0Out);

const optOptStrRowsMake1Out = e.octo_alloc(16n);
e.wasm_optoptstr_rows_make(optOptStrRowsMake1Out, 1n);
const optOptStrRowsMake1 = readOptOptStrRows(optOptStrRowsMake1Out);
check(
  optOptStrRowsMake1.len === 0,
  `optoptstr rows make1 ${optOptStrRowsMake1.len}`,
);
console.log(`wasm_optoptstr_rows_make1=${optOptStrRowsMake1.len}`);
if (optOptStrRowsMake1.ptr !== 0) e.octo_free(optOptStrRowsMake1.ptr);
e.octo_free(optOptStrRowsMake1Out);

const optOptStrRowsMake2Out = e.octo_alloc(16n);
e.wasm_optoptstr_rows_make(optOptStrRowsMake2Out, 2n);
const optOptStrRowsMake2 = readOptOptStrRows(optOptStrRowsMake2Out);
const optOptStrRowsMake2Text = optOptStrRowsMake2.rows
  .map(showOptOptStr)
  .join(";");
check(
  optOptStrRowsMake2Text === "none:0,0,0",
  `optoptstr rows make2 ${optOptStrRowsMake2Text}`,
);
console.log(`wasm_optoptstr_rows_make2=${optOptStrRowsMake2Text}`);
e.octo_free(optOptStrRowsMake2.ptr);
e.octo_free(optOptStrRowsMake2Out);

// Option[Option[Option[Str]]] C ABI values and list rows (D369): 40-byte
// rows with wasm32 layout {i64 outer tag, i64 mid tag, i64 inner tag,
// i32 ptr + pad, i64 len}.
function allocOptOptOptStrRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 40));
  rows.forEach((row, index) => {
    const base = ptr + index * 40;
    dv().setBigInt64(base, BigInt(row[0]), true);
    dv().setBigInt64(base + 8, BigInt(row[1]), true);
    dv().setBigInt64(base + 16, BigInt(row[2]), true);
    dv().setInt32(base + 24, row[3], true);
    dv().setBigInt64(base + 32, BigInt(row[4]), true);
  });
  return { ptr, len: rows.length };
}

function readOptOptOptStr(out) {
  const base = Number(out);
  return [
    Number(dv().getBigInt64(base, true)),
    Number(dv().getBigInt64(base + 8, true)),
    Number(dv().getBigInt64(base + 16, true)),
    dv().getInt32(base + 24, true),
    Number(dv().getBigInt64(base + 32, true)),
  ];
}

function readOptOptOptStrRows(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 40;
    rows.push([
      Number(dv().getBigInt64(base, true)),
      Number(dv().getBigInt64(base + 8, true)),
      Number(dv().getBigInt64(base + 16, true)),
      dv().getInt32(base + 24, true),
      Number(dv().getBigInt64(base + 32, true)),
    ]);
  }
  return { ...list, rows };
}

function showOptOptOptStr(row) {
  if (row[0] !== 0) return `none:${row.slice(1).join(",")}`;
  if (row[1] !== 0) return `mid_none:${row.slice(1).join(",")}`;
  if (row[2] !== 0) return `inner_none:${row.slice(1).join(",")}`;
  const text = row[4] === 0
    ? ""
    : decoder.decode(new Uint8Array(e.memory.buffer, row[3], row[4]));
  return `some:${text}`;
}

const optOptOptStrEchoSomeOut = e.octo_alloc(40n);
const optOptOptStrEchoSomeStr = allocString("hi");
e.wasm_optoptoptstr_echo(
  optOptOptStrEchoSomeOut,
  0n,
  0n,
  0n,
  optOptOptStrEchoSomeStr.ptr,
  BigInt(optOptOptStrEchoSomeStr.len),
);
const optOptOptStrEchoSome = readOptOptOptStr(optOptOptStrEchoSomeOut);
const optOptOptStrEchoSomeText = showOptOptOptStr(optOptOptStrEchoSome);
check(
  optOptOptStrEchoSomeText === "some:hi" && optOptOptStrEchoSome[4] === 2,
  `optoptoptstr echo some ${optOptOptStrEchoSome.join(",")}:${optOptOptStrEchoSomeText}`,
);
console.log(
  `wasm_optoptoptstr_echo_some=${optOptOptStrEchoSome[0]}:${optOptOptStrEchoSome[1]}:${optOptOptStrEchoSome[2]},${optOptOptStrEchoSomeText},${optOptOptStrEchoSome[4]}`,
);
e.octo_free(optOptOptStrEchoSome[3]);
e.octo_free(optOptOptStrEchoSomeOut);

const optOptOptStrEchoMidNoneOut = e.octo_alloc(40n);
e.wasm_optoptoptstr_echo(optOptOptStrEchoMidNoneOut, 0n, 1n, 9n, 11, 13n);
const optOptOptStrEchoMidNone = readOptOptOptStr(optOptOptStrEchoMidNoneOut);
check(
  optOptOptStrEchoMidNone.join(",") === "0,1,0,0,0",
  `optoptoptstr echo mid none ${optOptOptStrEchoMidNone}`,
);
console.log(`wasm_optoptoptstr_echo_mid_none=${optOptOptStrEchoMidNone.join(",")}`);
e.octo_free(optOptOptStrEchoMidNoneOut);

const optOptOptStrEchoInnerNoneOut = e.octo_alloc(40n);
e.wasm_optoptoptstr_echo(optOptOptStrEchoInnerNoneOut, 0n, 0n, 1n, 11, 13n);
const optOptOptStrEchoInnerNone = readOptOptOptStr(optOptOptStrEchoInnerNoneOut);
check(
  optOptOptStrEchoInnerNone.join(",") === "0,0,1,0,0",
  `optoptoptstr echo inner none ${optOptOptStrEchoInnerNone}`,
);
console.log(
  `wasm_optoptoptstr_echo_inner_none=${optOptOptStrEchoInnerNone.join(",")}`,
);
e.octo_free(optOptOptStrEchoInnerNoneOut);

const optOptOptStrEchoNoneOut = e.octo_alloc(40n);
e.wasm_optoptoptstr_echo(optOptOptStrEchoNoneOut, 3n, 5n, 7n, 11, 13n);
const optOptOptStrEchoNone = readOptOptOptStr(optOptOptStrEchoNoneOut);
check(
  optOptOptStrEchoNone.join(",") === "1,0,0,0,0",
  `optoptoptstr echo none ${optOptOptStrEchoNone}`,
);
console.log(`wasm_optoptoptstr_echo_none=${optOptOptStrEchoNone.join(",")}`);
e.octo_free(optOptOptStrEchoNoneOut);

for (const which of [0n, 1n, 2n, 3n]) {
  const out = e.octo_alloc(40n);
  e.wasm_optoptoptstr_make(out, which);
  const row = readOptOptOptStr(out);
  const text = showOptOptOptStr(row);
  if (which === 0n) {
    check(
      text === "some:made!" && row[4] === 5,
      `optoptoptstr make0 ${row.join(",")}:${text}`,
    );
    e.octo_free(row[3]);
  } else if (which === 1n) {
    check(
      row.join(",") === "0,0,1,0,0",
      `optoptoptstr make1 ${row}`,
    );
  } else if (which === 2n) {
    check(
      row.join(",") === "0,1,0,0,0",
      `optoptoptstr make2 ${row}`,
    );
  } else {
    check(
      row.join(",") === "1,0,0,0,0",
      `optoptoptstr make3 ${row}`,
    );
  }
  const makeDetail = which === 0n ? `,${row[4]}` : "";
  console.log(
    `wasm_optoptoptstr_make${which}=${row[0]}:${row[1]}:${row[2]},${text}${makeDetail}`,
  );
  e.octo_free(out);
}

const optOptOptStrWrapSomeOut = e.octo_alloc(40n);
const optOptOptStrWrapSomeStr = allocString("x");
e.wasm_optoptoptstr_wrap(
  optOptOptStrWrapSomeOut,
  0n,
  0n,
  0n,
  optOptOptStrWrapSomeStr.ptr,
  BigInt(optOptOptStrWrapSomeStr.len),
);
const optOptOptStrWrapSome = readOptOptOptStr(optOptOptStrWrapSomeOut);
const optOptOptStrWrapSomeText = showOptOptOptStr(optOptOptStrWrapSome);
check(
  optOptOptStrWrapSomeText === "some:<x>",
  `optoptoptstr wrap some ${optOptOptStrWrapSome.join(",")}:${optOptOptStrWrapSomeText}`,
);
console.log(`wasm_optoptoptstr_wrap_some=${optOptOptStrWrapSomeText}`);
e.octo_free(optOptOptStrWrapSome[3]);
e.octo_free(optOptOptStrWrapSomeOut);

const optOptOptStrWrapInnerNoneOut = e.octo_alloc(40n);
e.wasm_optoptoptstr_wrap(optOptOptStrWrapInnerNoneOut, 0n, 0n, 1n, 0, 0n);
const optOptOptStrWrapInnerNone = readOptOptOptStr(optOptOptStrWrapInnerNoneOut);
check(
  optOptOptStrWrapInnerNone.join(",") === "0,0,1,0,0",
  `optoptoptstr wrap inner none ${optOptOptStrWrapInnerNone}`,
);
console.log(
  `wasm_optoptoptstr_wrap_inner_none=${optOptOptStrWrapInnerNone.join(",")}`,
);
e.octo_free(optOptOptStrWrapInnerNoneOut);

const optOptOptStrWrapNoneOut = e.octo_alloc(40n);
e.wasm_optoptoptstr_wrap(optOptOptStrWrapNoneOut, 3n, 5n, 7n, 11, 13n);
const optOptOptStrWrapNone = readOptOptOptStr(optOptOptStrWrapNoneOut);
check(
  optOptOptStrWrapNone.join(",") === "1,0,0,0,0",
  `optoptoptstr wrap none ${optOptOptStrWrapNone}`,
);
console.log(`wasm_optoptoptstr_wrap_none=${optOptOptStrWrapNone.join(",")}`);
e.octo_free(optOptOptStrWrapNoneOut);

const optOptOptStrRowsEchoOut = e.octo_alloc(16n);
const optOptOptStrRowsEchoStr = allocString("oops");
const optOptOptStrRowsEchoIn = allocOptOptOptStrRows([
  [0, 0, 0, optOptOptStrRowsEchoStr.ptr, optOptOptStrRowsEchoStr.len],
  [0, 0, 1, 0, 0],
  [0, 1, 9, 0, 0],
  [3, 5, 7, 11, 13],
]);
e.wasm_optoptoptstr_rows_echo(
  optOptOptStrRowsEchoOut,
  optOptOptStrRowsEchoIn.ptr,
  BigInt(optOptOptStrRowsEchoIn.len),
);
const optOptOptStrRowsEcho = readOptOptOptStrRows(optOptOptStrRowsEchoOut);
const optOptOptStrRowsEchoText = optOptOptStrRowsEcho.rows
  .map(showOptOptOptStr)
  .join(";");
check(
  optOptOptStrRowsEchoText === "some:oops;inner_none:0,1,0,0;mid_none:1,0,0,0;none:0,0,0,0",
  `optoptoptstr rows echo ${optOptOptStrRowsEchoText}`,
);
console.log(`wasm_optoptoptstr_rows_echo=${optOptOptStrRowsEchoText}`);
e.octo_free(optOptOptStrRowsEcho.rows[0][3]);
e.octo_free(optOptOptStrRowsEcho.ptr);
e.octo_free(optOptOptStrRowsEchoOut);

const optOptOptStrRowsMake0Out = e.octo_alloc(16n);
e.wasm_optoptoptstr_rows_make(optOptOptStrRowsMake0Out, 0n);
const optOptOptStrRowsMake0 = readOptOptOptStrRows(optOptOptStrRowsMake0Out);
const optOptOptStrRowsMake0Text = optOptOptStrRowsMake0.rows
  .map(showOptOptOptStr)
  .join(";");
check(
  optOptOptStrRowsMake0Text === "some:ab;inner_none:0,1,0,0;mid_none:1,0,0,0;none:0,0,0,0",
  `optoptoptstr rows make0 ${optOptOptStrRowsMake0Text}`,
);
console.log(`wasm_optoptoptstr_rows_make0=${optOptOptStrRowsMake0Text}`);
e.octo_free(optOptOptStrRowsMake0.rows[0][3]);
e.octo_free(optOptOptStrRowsMake0.ptr);
e.octo_free(optOptOptStrRowsMake0Out);

const optOptOptStrRowsMake1Out = e.octo_alloc(16n);
e.wasm_optoptoptstr_rows_make(optOptOptStrRowsMake1Out, 1n);
const optOptOptStrRowsMake1 = readOptOptOptStrRows(optOptOptStrRowsMake1Out);
check(
  optOptOptStrRowsMake1.len === 0,
  `optoptoptstr rows make1 ${optOptOptStrRowsMake1.len}`,
);
console.log(`wasm_optoptoptstr_rows_make1=${optOptOptStrRowsMake1.len}`);
if (optOptOptStrRowsMake1.ptr !== 0) e.octo_free(optOptOptStrRowsMake1.ptr);
e.octo_free(optOptOptStrRowsMake1Out);

const optOptOptStrRowsMake2Out = e.octo_alloc(16n);
e.wasm_optoptoptstr_rows_make(optOptOptStrRowsMake2Out, 2n);
const optOptOptStrRowsMake2 = readOptOptOptStrRows(optOptOptStrRowsMake2Out);
const optOptOptStrRowsMake2Text = optOptOptStrRowsMake2.rows
  .map(showOptOptOptStr)
  .join(";");
check(
  optOptOptStrRowsMake2Text === "none:0,0,0,0",
  `optoptoptstr rows make2 ${optOptOptStrRowsMake2Text}`,
);
console.log(`wasm_optoptoptstr_rows_make2=${optOptOptStrRowsMake2Text}`);
e.octo_free(optOptOptStrRowsMake2.ptr);
e.octo_free(optOptOptStrRowsMake2Out);

// Option[Option[Option[Option[Str]]]] C ABI values and list rows (D370):
// 48-byte rows with wasm32 layout {i64 outer tag, i64 second tag, i64 third
// tag, i64 inner tag, i32 ptr + pad, i64 len}.
function allocOptOptOptOptStrRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 48));
  rows.forEach((row, index) => {
    const base = ptr + index * 48;
    dv().setBigInt64(base, BigInt(row[0]), true);
    dv().setBigInt64(base + 8, BigInt(row[1]), true);
    dv().setBigInt64(base + 16, BigInt(row[2]), true);
    dv().setBigInt64(base + 24, BigInt(row[3]), true);
    dv().setInt32(base + 32, row[4], true);
    dv().setBigInt64(base + 40, BigInt(row[5]), true);
  });
  return { ptr, len: rows.length };
}

function readOptOptOptOptStr(out) {
  const base = Number(out);
  return [
    Number(dv().getBigInt64(base, true)),
    Number(dv().getBigInt64(base + 8, true)),
    Number(dv().getBigInt64(base + 16, true)),
    Number(dv().getBigInt64(base + 24, true)),
    dv().getInt32(base + 32, true),
    Number(dv().getBigInt64(base + 40, true)),
  ];
}

function readOptOptOptOptStrRows(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 48;
    rows.push([
      Number(dv().getBigInt64(base, true)),
      Number(dv().getBigInt64(base + 8, true)),
      Number(dv().getBigInt64(base + 16, true)),
      Number(dv().getBigInt64(base + 24, true)),
      dv().getInt32(base + 32, true),
      Number(dv().getBigInt64(base + 40, true)),
    ]);
  }
  return { ...list, rows };
}

function showOptOptOptOptStr(row) {
  if (row[0] !== 0) return `none:${row.slice(1).join(",")}`;
  if (row[1] !== 0) return `mid_none:${row.slice(1).join(",")}`;
  if (row[2] !== 0) return `mid2_none:${row.slice(1).join(",")}`;
  if (row[3] !== 0) return `inner_none:${row.slice(1).join(",")}`;
  const text = row[5] === 0
    ? ""
    : decoder.decode(new Uint8Array(e.memory.buffer, row[4], row[5]));
  return `some:${text}`;
}

const optOptOptOptStrEchoSomeOut = e.octo_alloc(48n);
const optOptOptOptStrEchoSomeStr = allocString("hi");
e.wasm_optoptoptoptstr_echo(
  optOptOptOptStrEchoSomeOut,
  0n,
  0n,
  0n,
  0n,
  optOptOptOptStrEchoSomeStr.ptr,
  BigInt(optOptOptOptStrEchoSomeStr.len),
);
const optOptOptOptStrEchoSome = readOptOptOptOptStr(optOptOptOptStrEchoSomeOut);
const optOptOptOptStrEchoSomeText = showOptOptOptOptStr(optOptOptOptStrEchoSome);
check(
  optOptOptOptStrEchoSomeText === "some:hi" && optOptOptOptStrEchoSome[5] === 2,
  `optoptoptoptstr echo some ${optOptOptOptStrEchoSome.join(",")}:${optOptOptOptStrEchoSomeText}`,
);
console.log(
  `wasm_optoptoptoptstr_echo_some=${optOptOptOptStrEchoSome[0]}:${optOptOptOptStrEchoSome[1]}:${optOptOptOptStrEchoSome[2]}:${optOptOptOptStrEchoSome[3]},${optOptOptOptStrEchoSomeText},${optOptOptOptStrEchoSome[5]}`,
);
e.octo_free(optOptOptOptStrEchoSome[4]);
e.octo_free(optOptOptOptStrEchoSomeOut);

const optOptOptOptStrEchoMidNoneOut = e.octo_alloc(48n);
e.wasm_optoptoptoptstr_echo(optOptOptOptStrEchoMidNoneOut, 0n, 1n, 9n, 11n, 13, 15n);
const optOptOptOptStrEchoMidNone = readOptOptOptOptStr(optOptOptOptStrEchoMidNoneOut);
check(
  optOptOptOptStrEchoMidNone.join(",") === "0,1,0,0,0,0",
  `optoptoptoptstr echo mid none ${optOptOptOptStrEchoMidNone}`,
);
console.log(`wasm_optoptoptoptstr_echo_mid_none=${optOptOptOptStrEchoMidNone.join(",")}`);
e.octo_free(optOptOptOptStrEchoMidNoneOut);

const optOptOptOptStrEchoMid2NoneOut = e.octo_alloc(48n);
e.wasm_optoptoptoptstr_echo(optOptOptOptStrEchoMid2NoneOut, 0n, 0n, 1n, 9n, 11, 13n);
const optOptOptOptStrEchoMid2None = readOptOptOptOptStr(optOptOptOptStrEchoMid2NoneOut);
check(
  optOptOptOptStrEchoMid2None.join(",") === "0,0,1,0,0,0",
  `optoptoptoptstr echo mid2 none ${optOptOptOptStrEchoMid2None}`,
);
console.log(
  `wasm_optoptoptoptstr_echo_mid2_none=${optOptOptOptStrEchoMid2None.join(",")}`,
);
e.octo_free(optOptOptOptStrEchoMid2NoneOut);

const optOptOptOptStrEchoInnerNoneOut = e.octo_alloc(48n);
e.wasm_optoptoptoptstr_echo(optOptOptOptStrEchoInnerNoneOut, 0n, 0n, 0n, 1n, 11, 13n);
const optOptOptOptStrEchoInnerNone = readOptOptOptOptStr(optOptOptOptStrEchoInnerNoneOut);
check(
  optOptOptOptStrEchoInnerNone.join(",") === "0,0,0,1,0,0",
  `optoptoptoptstr echo inner none ${optOptOptOptStrEchoInnerNone}`,
);
console.log(
  `wasm_optoptoptoptstr_echo_inner_none=${optOptOptOptStrEchoInnerNone.join(",")}`,
);
e.octo_free(optOptOptOptStrEchoInnerNoneOut);

const optOptOptOptStrEchoNoneOut = e.octo_alloc(48n);
e.wasm_optoptoptoptstr_echo(optOptOptOptStrEchoNoneOut, 3n, 5n, 7n, 9n, 11, 13n);
const optOptOptOptStrEchoNone = readOptOptOptOptStr(optOptOptOptStrEchoNoneOut);
check(
  optOptOptOptStrEchoNone.join(",") === "1,0,0,0,0,0",
  `optoptoptoptstr echo none ${optOptOptOptStrEchoNone}`,
);
console.log(`wasm_optoptoptoptstr_echo_none=${optOptOptOptStrEchoNone.join(",")}`);
e.octo_free(optOptOptOptStrEchoNoneOut);

for (const which of [0n, 1n, 2n, 3n, 4n]) {
  const out = e.octo_alloc(48n);
  e.wasm_optoptoptoptstr_make(out, which);
  const row = readOptOptOptOptStr(out);
  const text = showOptOptOptOptStr(row);
  if (which === 0n) {
    check(
      text === "some:made!" && row[5] === 5,
      `optoptoptoptstr make0 ${row.join(",")}:${text}`,
    );
    e.octo_free(row[4]);
  } else if (which === 1n) {
    check(
      row.join(",") === "0,0,0,1,0,0",
      `optoptoptoptstr make1 ${row}`,
    );
  } else if (which === 2n) {
    check(
      row.join(",") === "0,0,1,0,0,0",
      `optoptoptoptstr make2 ${row}`,
    );
  } else if (which === 3n) {
    check(
      row.join(",") === "0,1,0,0,0,0",
      `optoptoptoptstr make3 ${row}`,
    );
  } else {
    check(
      row.join(",") === "1,0,0,0,0,0",
      `optoptoptoptstr make4 ${row}`,
    );
  }
  const makeDetail = which === 0n ? `,${row[5]}` : "";
  console.log(
    `wasm_optoptoptoptstr_make${which}=${row[0]}:${row[1]}:${row[2]}:${row[3]},${text}${makeDetail}`,
  );
  e.octo_free(out);
}

const optOptOptOptStrWrapSomeOut = e.octo_alloc(48n);
const optOptOptOptStrWrapSomeStr = allocString("x");
e.wasm_optoptoptoptstr_wrap(
  optOptOptOptStrWrapSomeOut,
  0n,
  0n,
  0n,
  0n,
  optOptOptOptStrWrapSomeStr.ptr,
  BigInt(optOptOptOptStrWrapSomeStr.len),
);
const optOptOptOptStrWrapSome = readOptOptOptOptStr(optOptOptOptStrWrapSomeOut);
const optOptOptOptStrWrapSomeText = showOptOptOptOptStr(optOptOptOptStrWrapSome);
check(
  optOptOptOptStrWrapSomeText === "some:<x>",
  `optoptoptoptstr wrap some ${optOptOptOptStrWrapSome.join(",")}:${optOptOptOptStrWrapSomeText}`,
);
console.log(`wasm_optoptoptoptstr_wrap_some=${optOptOptOptStrWrapSomeText}`);
e.octo_free(optOptOptOptStrWrapSome[4]);
e.octo_free(optOptOptOptStrWrapSomeOut);

const optOptOptOptStrWrapInnerNoneOut = e.octo_alloc(48n);
e.wasm_optoptoptoptstr_wrap(optOptOptOptStrWrapInnerNoneOut, 0n, 0n, 0n, 1n, 0, 0n);
const optOptOptOptStrWrapInnerNone = readOptOptOptOptStr(optOptOptOptStrWrapInnerNoneOut);
check(
  optOptOptOptStrWrapInnerNone.join(",") === "0,0,0,1,0,0",
  `optoptoptoptstr wrap inner none ${optOptOptOptStrWrapInnerNone}`,
);
console.log(
  `wasm_optoptoptoptstr_wrap_inner_none=${optOptOptOptStrWrapInnerNone.join(",")}`,
);
e.octo_free(optOptOptOptStrWrapInnerNoneOut);

const optOptOptOptStrWrapNoneOut = e.octo_alloc(48n);
e.wasm_optoptoptoptstr_wrap(optOptOptOptStrWrapNoneOut, 3n, 5n, 7n, 9n, 11, 13n);
const optOptOptOptStrWrapNone = readOptOptOptOptStr(optOptOptOptStrWrapNoneOut);
check(
  optOptOptOptStrWrapNone.join(",") === "1,0,0,0,0,0",
  `optoptoptoptstr wrap none ${optOptOptOptStrWrapNone}`,
);
console.log(`wasm_optoptoptoptstr_wrap_none=${optOptOptOptStrWrapNone.join(",")}`);
e.octo_free(optOptOptOptStrWrapNoneOut);

const optOptOptOptStrRowsEchoOut = e.octo_alloc(16n);
const optOptOptOptStrRowsEchoStr = allocString("oops");
const optOptOptOptStrRowsEchoIn = allocOptOptOptOptStrRows([
  [0, 0, 0, 0, optOptOptOptStrRowsEchoStr.ptr, optOptOptOptStrRowsEchoStr.len],
  [0, 0, 0, 1, 0, 0],
  [0, 0, 1, 0, 0, 0],
  [0, 1, 0, 0, 0, 0],
  [3, 5, 7, 9, 11, 13],
]);
e.wasm_optoptoptoptstr_rows_echo(
  optOptOptOptStrRowsEchoOut,
  optOptOptOptStrRowsEchoIn.ptr,
  BigInt(optOptOptOptStrRowsEchoIn.len),
);
const optOptOptOptStrRowsEcho = readOptOptOptOptStrRows(optOptOptOptStrRowsEchoOut);
const optOptOptOptStrRowsEchoText = optOptOptOptStrRowsEcho.rows
  .map(showOptOptOptOptStr)
  .join(";");
check(
  optOptOptOptStrRowsEchoText ===
    "some:oops;inner_none:0,0,1,0,0;mid2_none:0,1,0,0,0;mid_none:1,0,0,0,0;none:0,0,0,0,0",
  `optoptoptoptstr rows echo ${optOptOptOptStrRowsEchoText}`,
);
console.log(`wasm_optoptoptoptstr_rows_echo=${optOptOptOptStrRowsEchoText}`);
e.octo_free(optOptOptOptStrRowsEcho.rows[0][4]);
e.octo_free(optOptOptOptStrRowsEcho.ptr);
e.octo_free(optOptOptOptStrRowsEchoOut);

const optOptOptOptStrRowsMake0Out = e.octo_alloc(16n);
e.wasm_optoptoptoptstr_rows_make(optOptOptOptStrRowsMake0Out, 0n);
const optOptOptOptStrRowsMake0 = readOptOptOptOptStrRows(optOptOptOptStrRowsMake0Out);
const optOptOptOptStrRowsMake0Text = optOptOptOptStrRowsMake0.rows
  .map(showOptOptOptOptStr)
  .join(";");
check(
  optOptOptOptStrRowsMake0Text ===
    "some:ab;inner_none:0,0,1,0,0;mid2_none:0,1,0,0,0;mid_none:1,0,0,0,0;none:0,0,0,0,0",
  `optoptoptoptstr rows make0 ${optOptOptOptStrRowsMake0Text}`,
);
console.log(`wasm_optoptoptoptstr_rows_make0=${optOptOptOptStrRowsMake0Text}`);
e.octo_free(optOptOptOptStrRowsMake0.rows[0][4]);
e.octo_free(optOptOptOptStrRowsMake0.ptr);
e.octo_free(optOptOptOptStrRowsMake0Out);

const optOptOptOptStrRowsMake1Out = e.octo_alloc(16n);
e.wasm_optoptoptoptstr_rows_make(optOptOptOptStrRowsMake1Out, 1n);
const optOptOptOptStrRowsMake1 = readOptOptOptOptStrRows(optOptOptOptStrRowsMake1Out);
check(
  optOptOptOptStrRowsMake1.len === 0,
  `optoptoptoptstr rows make1 ${optOptOptOptStrRowsMake1.len}`,
);
console.log(`wasm_optoptoptoptstr_rows_make1=${optOptOptOptStrRowsMake1.len}`);
if (optOptOptOptStrRowsMake1.ptr !== 0) e.octo_free(optOptOptOptStrRowsMake1.ptr);
e.octo_free(optOptOptOptStrRowsMake1Out);

const optOptOptOptStrRowsMake2Out = e.octo_alloc(16n);
e.wasm_optoptoptoptstr_rows_make(optOptOptOptStrRowsMake2Out, 2n);
const optOptOptOptStrRowsMake2 = readOptOptOptOptStrRows(optOptOptOptStrRowsMake2Out);
const optOptOptOptStrRowsMake2Text = optOptOptOptStrRowsMake2.rows
  .map(showOptOptOptOptStr)
  .join(";");
check(
  optOptOptOptStrRowsMake2Text === "none:0,0,0,0,0",
  `optoptoptoptstr rows make2 ${optOptOptOptStrRowsMake2Text}`,
);
console.log(`wasm_optoptoptoptstr_rows_make2=${optOptOptOptStrRowsMake2Text}`);
e.octo_free(optOptOptOptStrRowsMake2.ptr);
e.octo_free(optOptOptOptStrRowsMake2Out);

// Option[Option[Option[Option[Option[Str]]]]] C ABI values and list rows
// (D371): 56-byte rows with wasm32 layout {i64 outer tag, i64 second tag, i64
// third tag, i64 fourth tag, i64 inner tag, i32 ptr + pad, i64 len}.
function allocOpt5StrRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 56));
  rows.forEach((row, index) => {
    const base = ptr + index * 56;
    dv().setBigInt64(base, BigInt(row[0]), true);
    dv().setBigInt64(base + 8, BigInt(row[1]), true);
    dv().setBigInt64(base + 16, BigInt(row[2]), true);
    dv().setBigInt64(base + 24, BigInt(row[3]), true);
    dv().setBigInt64(base + 32, BigInt(row[4]), true);
    dv().setInt32(base + 40, row[5], true);
    dv().setBigInt64(base + 48, BigInt(row[6]), true);
  });
  return { ptr, len: rows.length };
}

function readOpt5Str(out) {
  const base = Number(out);
  return [
    Number(dv().getBigInt64(base, true)),
    Number(dv().getBigInt64(base + 8, true)),
    Number(dv().getBigInt64(base + 16, true)),
    Number(dv().getBigInt64(base + 24, true)),
    Number(dv().getBigInt64(base + 32, true)),
    dv().getInt32(base + 40, true),
    Number(dv().getBigInt64(base + 48, true)),
  ];
}

function readOpt5StrRows(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 56;
    rows.push([
      Number(dv().getBigInt64(base, true)),
      Number(dv().getBigInt64(base + 8, true)),
      Number(dv().getBigInt64(base + 16, true)),
      Number(dv().getBigInt64(base + 24, true)),
      Number(dv().getBigInt64(base + 32, true)),
      dv().getInt32(base + 40, true),
      Number(dv().getBigInt64(base + 48, true)),
    ]);
  }
  return { ...list, rows };
}

function showOpt5Str(row) {
  if (row[0] !== 0) return "none";
  if (row[1] !== 0) return "mid_none";
  if (row[2] !== 0) return "mid2_none";
  if (row[3] !== 0) return "mid3_none";
  if (row[4] !== 0) return "inner_none";
  const text = row[6] === 0
    ? ""
    : decoder.decode(new Uint8Array(e.memory.buffer, row[5], row[6]));
  return `some:${text}`;
}

const opt5StrEchoSomeOut = e.octo_alloc(56n);
const opt5StrEchoSomeStr = allocString("hi");
e.wasm_optoptoptoptoptstr_echo(
  opt5StrEchoSomeOut,
  0n,
  0n,
  0n,
  0n,
  0n,
  opt5StrEchoSomeStr.ptr,
  BigInt(opt5StrEchoSomeStr.len),
);
const opt5StrEchoSome = readOpt5Str(opt5StrEchoSomeOut);
const opt5StrEchoSomeText = showOpt5Str(opt5StrEchoSome);
check(
  opt5StrEchoSomeText === "some:hi" && opt5StrEchoSome[6] === 2,
  `opt5str echo some ${opt5StrEchoSome.join(",")}:${opt5StrEchoSomeText}`,
);
console.log(
  `wasm_opt5str_echo_some=${opt5StrEchoSome[0]}:${opt5StrEchoSome[1]}:${opt5StrEchoSome[2]}:${opt5StrEchoSome[3]}:${opt5StrEchoSome[4]},${opt5StrEchoSomeText},${opt5StrEchoSome[6]}`,
);
e.octo_free(opt5StrEchoSome[5]);
e.octo_free(opt5StrEchoSomeOut);

for (const [label, tags, expected] of [
  ["mid_none", [0n, 1n, 9n, 11n, 13n], "0,1,0,0,0,0,0"],
  ["mid3_none", [0n, 0n, 0n, 1n, 9n], "0,0,0,1,0,0,0"],
  ["inner_none", [0n, 0n, 0n, 0n, 1n], "0,0,0,0,1,0,0"],
  ["none", [3n, 5n, 7n, 9n, 11n], "1,0,0,0,0,0,0"],
]) {
  const out = e.octo_alloc(56n);
  e.wasm_optoptoptoptoptstr_echo(out, tags[0], tags[1], tags[2], tags[3], tags[4], 13, 15n);
  const row = readOpt5Str(out);
  const text = showOpt5Str(row);
  check(
    row.join(",") === expected,
    `opt5str echo ${label} ${row.join(",")}`,
  );
  console.log(`wasm_opt5str_echo_${label}=${row.join(",")}`);
  console.log(`wasm_opt5str_echo_${label}_text=${text}`);
  e.octo_free(out);
}

for (const which of [0n, 1n, 2n, 3n, 4n, 5n]) {
  const out = e.octo_alloc(56n);
  e.wasm_optoptoptoptoptstr_make(out, which);
  const row = readOpt5Str(out);
  const text = showOpt5Str(row);
  const expected = {
    0: "0,0,0,0,0",
    1: "0,0,0,0,1,0,0",
    2: "0,0,0,1,0,0,0",
    3: "0,0,1,0,0,0,0",
    4: "0,1,0,0,0,0,0",
    5: "1,0,0,0,0,0,0",
  }[Number(which)];
  check(
    which === 0n
      ? row[0] === 0 && row[1] === 0 && row[2] === 0 && row[3] === 0 && row[4] === 0 && row[6] === 5
      : row.join(",") === expected,
    `opt5str make${which} ${row.join(",")}:${text}`,
  );
  if (which === 0n) e.octo_free(row[5]);
  console.log(
    `wasm_opt5str_make${which}=${row[0]}:${row[1]}:${row[2]}:${row[3]}:${row[4]},${text}${which === 0n ? `,${row[6]}` : ""}`,
  );
  e.octo_free(out);
}

const opt5StrRowsEchoOut = e.octo_alloc(16n);
const opt5StrRowsEchoStr = allocString("oops");
const opt5StrRowsEchoIn = allocOpt5StrRows([
  [0, 0, 0, 0, 0, opt5StrRowsEchoStr.ptr, opt5StrRowsEchoStr.len],
  [0, 0, 0, 0, 1, 0, 0],
  [0, 0, 0, 1, 0, 0, 0],
  [0, 0, 1, 0, 0, 0, 0],
  [0, 1, 0, 0, 0, 0, 0],
  [3, 5, 7, 9, 11, 13, 15],
]);
e.wasm_optoptoptoptoptstr_rows_echo(
  opt5StrRowsEchoOut,
  opt5StrRowsEchoIn.ptr,
  BigInt(opt5StrRowsEchoIn.len),
);
const opt5StrRowsEcho = readOpt5StrRows(opt5StrRowsEchoOut);
const opt5StrRowsEchoText = opt5StrRowsEcho.rows
  .map(showOpt5Str)
  .join(";");
check(
  opt5StrRowsEchoText === "some:oops;inner_none;mid3_none;mid2_none;mid_none;none",
  `opt5str rows echo ${opt5StrRowsEchoText}`,
);
console.log(`wasm_opt5str_rows_echo=${opt5StrRowsEchoText}`);
e.octo_free(opt5StrRowsEcho.rows[0][5]);
e.octo_free(opt5StrRowsEcho.ptr);
e.octo_free(opt5StrRowsEchoOut);

const opt5StrRowsMake0Out = e.octo_alloc(16n);
e.wasm_optoptoptoptoptstr_rows_make(opt5StrRowsMake0Out, 0n);
const opt5StrRowsMake0 = readOpt5StrRows(opt5StrRowsMake0Out);
const opt5StrRowsMake0Text = opt5StrRowsMake0.rows
  .map(showOpt5Str)
  .join(";");
check(
  opt5StrRowsMake0Text === "some:ab;inner_none;mid3_none;mid2_none;mid_none;none",
  `opt5str rows make0 ${opt5StrRowsMake0Text}`,
);
console.log(`wasm_opt5str_rows_make0=${opt5StrRowsMake0Text}`);
e.octo_free(opt5StrRowsMake0.rows[0][5]);
e.octo_free(opt5StrRowsMake0.ptr);
e.octo_free(opt5StrRowsMake0Out);

const opt5StrRowsMake1Out = e.octo_alloc(16n);
e.wasm_optoptoptoptoptstr_rows_make(opt5StrRowsMake1Out, 1n);
const opt5StrRowsMake1 = readOpt5StrRows(opt5StrRowsMake1Out);
check(opt5StrRowsMake1.len === 0, `opt5str rows make1 ${opt5StrRowsMake1.len}`);
console.log(`wasm_opt5str_rows_make1=${opt5StrRowsMake1.len}`);
if (opt5StrRowsMake1.ptr !== 0) e.octo_free(opt5StrRowsMake1.ptr);
e.octo_free(opt5StrRowsMake1Out);

const opt5StrRowsMake2Out = e.octo_alloc(16n);
e.wasm_optoptoptoptoptstr_rows_make(opt5StrRowsMake2Out, 2n);
const opt5StrRowsMake2 = readOpt5StrRows(opt5StrRowsMake2Out);
const opt5StrRowsMake2Text = opt5StrRowsMake2.rows
  .map(showOpt5Str)
  .join(";");
check(
  opt5StrRowsMake2Text === "none",
  `opt5str rows make2 ${opt5StrRowsMake2Text}`,
);
console.log(`wasm_opt5str_rows_make2=${opt5StrRowsMake2Text}`);
e.octo_free(opt5StrRowsMake2.ptr);
e.octo_free(opt5StrRowsMake2Out);

// Result[Option[Str], Option[Str]] C ABI values and list rows (D372): 32-byte
// rows with wasm32 layout {i64 result tag, i64 option tag, i32 ptr + pad,
// i64 len}. Tag 0 is Ok/Some; nonzero tags normalize to 1.
function showResOptStr(row) {
  const branch = row[0] === 0 ? "ok" : `err${row[0]}`;
  return row[1] === 0 ? `${branch}:some:${optResRowText(row)}` : `${branch}:none`;
}

const optStrResEchoOkSomeOut = e.octo_alloc(32n);
const optStrResEchoOkSomeStr = allocString("hi");
e.wasm_optstrres_echo(
  optStrResEchoOkSomeOut,
  0n,
  0n,
  optStrResEchoOkSomeStr.ptr,
  BigInt(optStrResEchoOkSomeStr.len),
);
const optStrResEchoOkSome = readOptStrRes(optStrResEchoOkSomeOut);
const optStrResEchoOkSomeText = optResRowText(optStrResEchoOkSome);
check(
  optStrResEchoOkSome[0] === 0 && optStrResEchoOkSome[1] === 0 &&
    optStrResEchoOkSome[3] === 2 && optStrResEchoOkSomeText === "hi",
  `optstrres echo ok some ${optStrResEchoOkSome.join(",")}:${optStrResEchoOkSomeText}`,
);
console.log(
  `wasm_optstrres_echo_ok_some=${optStrResEchoOkSome[0]}:${optStrResEchoOkSome[1]},${optStrResEchoOkSomeText},${optStrResEchoOkSome[3]}`,
);
e.octo_free(optStrResEchoOkSome[2]);
e.octo_free(optStrResEchoOkSomeOut);

const optStrResEchoOkNoneOut = e.octo_alloc(32n);
e.wasm_optstrres_echo(optStrResEchoOkNoneOut, 0n, 9n, 11, 13n);
const optStrResEchoOkNone = readOptStrRes(optStrResEchoOkNoneOut);
check(
  optStrResEchoOkNone.join(",") === "0,1,0,0",
  `optstrres echo ok none ${optStrResEchoOkNone}`,
);
console.log(`wasm_optstrres_echo_ok_none=${optStrResEchoOkNone.join(",")}`);
e.octo_free(optStrResEchoOkNoneOut);

const optStrResEchoErrSomeOut = e.octo_alloc(32n);
const optStrResEchoErrSomeStr = allocString("oops");
e.wasm_optstrres_echo(
  optStrResEchoErrSomeOut,
  5n,
  0n,
  optStrResEchoErrSomeStr.ptr,
  BigInt(optStrResEchoErrSomeStr.len),
);
const optStrResEchoErrSome = readOptStrRes(optStrResEchoErrSomeOut);
const optStrResEchoErrSomeText = optResRowText(optStrResEchoErrSome);
check(
  optStrResEchoErrSome[0] === 1 && optStrResEchoErrSome[1] === 0 &&
    optStrResEchoErrSome[3] === 4 && optStrResEchoErrSomeText === "oops",
  `optstrres echo err some ${optStrResEchoErrSome.join(",")}:${optStrResEchoErrSomeText}`,
);
console.log(
  `wasm_optstrres_echo_err_some=${optStrResEchoErrSome[0]}:${optStrResEchoErrSome[1]},${optStrResEchoErrSomeText},${optStrResEchoErrSome[3]}`,
);
e.octo_free(optStrResEchoErrSome[2]);
e.octo_free(optStrResEchoErrSomeOut);

const optStrResEchoErrNoneOut = e.octo_alloc(32n);
e.wasm_optstrres_echo(optStrResEchoErrNoneOut, 3n, 9n, 11, 13n);
const optStrResEchoErrNone = readOptStrRes(optStrResEchoErrNoneOut);
check(
  optStrResEchoErrNone.join(",") === "1,1,0,0",
  `optstrres echo err none ${optStrResEchoErrNone}`,
);
console.log(`wasm_optstrres_echo_err_none=${optStrResEchoErrNone.join(",")}`);
e.octo_free(optStrResEchoErrNoneOut);

const optStrResMakeOutputs = [];
for (let which = 0; which < 4; which += 1) {
  const out = e.octo_alloc(32n);
  e.wasm_optstrres_make(out, BigInt(which));
  const row = readOptStrRes(out);
  optStrResMakeOutputs.push(row);
  console.log(`wasm_optstrres_make${which}=${showResOptStr(row)}`);
  if (row[1] === 0) e.octo_free(row[2]);
  e.octo_free(out);
}
check(
  optStrResMakeOutputs.map(showResOptStr).join(";") ===
    "ok:some:made!;ok:none;err1:some:bad?;err1:none",
  `optstrres make ${optStrResMakeOutputs.map(showResOptStr).join(";")}`,
);

const optStrResWrapOkOut = e.octo_alloc(32n);
const optStrResWrapOkStr = allocString("x");
e.wasm_optstrres_wrap(
  optStrResWrapOkOut,
  0n,
  0n,
  optStrResWrapOkStr.ptr,
  BigInt(optStrResWrapOkStr.len),
);
const optStrResWrapOk = readOptStrRes(optStrResWrapOkOut);
const optStrResWrapOkText = optResRowText(optStrResWrapOk);
check(
  optStrResWrapOk[0] === 1 && optStrResWrapOk[1] === 0 &&
    optStrResWrapOkText === "<x>",
  `optstrres wrap ok ${optStrResWrapOk.join(",")}:${optStrResWrapOkText}`,
);
console.log(`wasm_optstrres_wrap_ok=${optStrResWrapOkText}`);
e.octo_free(optStrResWrapOk[2]);
e.octo_free(optStrResWrapOkOut);

const optStrResWrapErrOut = e.octo_alloc(32n);
const optStrResWrapErrStr = allocString("y");
e.wasm_optstrres_wrap(
  optStrResWrapErrOut,
  4n,
  0n,
  optStrResWrapErrStr.ptr,
  BigInt(optStrResWrapErrStr.len),
);
const optStrResWrapErr = readOptStrRes(optStrResWrapErrOut);
const optStrResWrapErrText = optResRowText(optStrResWrapErr);
check(
  optStrResWrapErr[0] === 0 && optStrResWrapErr[1] === 0 &&
    optStrResWrapErrText === "y?",
  `optstrres wrap err ${optStrResWrapErr.join(",")}:${optStrResWrapErrText}`,
);
console.log(`wasm_optstrres_wrap_err=${optStrResWrapErrText}`);
e.octo_free(optStrResWrapErr[2]);
e.octo_free(optStrResWrapErrOut);

const optStrResWrapOkNoneOut = e.octo_alloc(32n);
e.wasm_optstrres_wrap(optStrResWrapOkNoneOut, 0n, 9n, 11, 13n);
const optStrResWrapOkNone = readOptStrRes(optStrResWrapOkNoneOut);
check(
  optStrResWrapOkNone.join(",") === "1,1,0,0",
  `optstrres wrap ok none ${optStrResWrapOkNone}`,
);
console.log(`wasm_optstrres_wrap_ok_none=${optStrResWrapOkNone.join(",")}`);
e.octo_free(optStrResWrapOkNoneOut);

const optStrResWrapErrNoneOut = e.octo_alloc(32n);
e.wasm_optstrres_wrap(optStrResWrapErrNoneOut, 2n, 9n, 11, 13n);
const optStrResWrapErrNone = readOptStrRes(optStrResWrapErrNoneOut);
check(
  optStrResWrapErrNone.join(",") === "0,1,0,0",
  `optstrres wrap err none ${optStrResWrapErrNone}`,
);
console.log(`wasm_optstrres_wrap_err_none=${optStrResWrapErrNone.join(",")}`);
e.octo_free(optStrResWrapErrNoneOut);

const optStrResRowsEchoOut = e.octo_alloc(16n);
const optStrResRowsEchoStr = allocString("oops");
const optStrResRowsEchoStr2 = allocString("z");
const optStrResRowsEchoIn = allocOptStrResRows([
  [0, 0, optStrResRowsEchoStr.ptr, optStrResRowsEchoStr.len],
  [0, 9, 11, 13],
  [3, 0, optStrResRowsEchoStr2.ptr, optStrResRowsEchoStr2.len],
  [7, 9, 11, 13],
]);
e.wasm_optstrres_rows_echo(
  optStrResRowsEchoOut,
  optStrResRowsEchoIn.ptr,
  BigInt(optStrResRowsEchoIn.len),
);
const optStrResRowsEcho = readOptStrResRows(optStrResRowsEchoOut);
const optStrResRowsEchoText = optStrResRowsEcho.rows
  .map(showResOptStr)
  .join(";");
check(
  optStrResRowsEchoText === "ok:some:oops;ok:none;err1:some:z;err1:none",
  `optstrres rows echo ${optStrResRowsEchoText}`,
);
console.log(`wasm_optstrres_rows_echo=${optStrResRowsEchoText}`);
e.octo_free(optStrResRowsEcho.rows[0][2]);
e.octo_free(optStrResRowsEcho.rows[2][2]);
e.octo_free(optStrResRowsEcho.ptr);
e.octo_free(optStrResRowsEchoOut);

const optStrResRowsMake0Out = e.octo_alloc(16n);
e.wasm_optstrres_rows_make(optStrResRowsMake0Out, 0n);
const optStrResRowsMake0 = readOptStrResRows(optStrResRowsMake0Out);
const optStrResRowsMake0Text = optStrResRowsMake0.rows
  .map(showResOptStr)
  .join(";");
check(
  optStrResRowsMake0Text === "ok:some:ab;ok:none;err1:some:cd;err1:none",
  `optstrres rows make0 ${optStrResRowsMake0Text}`,
);
console.log(`wasm_optstrres_rows_make0=${optStrResRowsMake0Text}`);
e.octo_free(optStrResRowsMake0.rows[0][2]);
e.octo_free(optStrResRowsMake0.rows[2][2]);
e.octo_free(optStrResRowsMake0.ptr);
e.octo_free(optStrResRowsMake0Out);

const optStrResRowsMake1Out = e.octo_alloc(16n);
e.wasm_optstrres_rows_make(optStrResRowsMake1Out, 1n);
const optStrResRowsMake1 = readOptStrResRows(optStrResRowsMake1Out);
check(
  optStrResRowsMake1.len === 0,
  `optstrres rows make1 ${optStrResRowsMake1.len}`,
);
console.log(`wasm_optstrres_rows_make1=${optStrResRowsMake1.len}`);
if (optStrResRowsMake1.ptr !== 0) e.octo_free(optStrResRowsMake1.ptr);
e.octo_free(optStrResRowsMake1Out);

const optStrResRowsMake2Out = e.octo_alloc(16n);
e.wasm_optstrres_rows_make(optStrResRowsMake2Out, 2n);
const optStrResRowsMake2 = readOptStrResRows(optStrResRowsMake2Out);
const optStrResRowsMake2Text = optStrResRowsMake2.rows
  .map(showResOptStr)
  .join(";");
check(
  optStrResRowsMake2Text === "err1:none",
  `optstrres rows make2 ${optStrResRowsMake2Text}`,
);
console.log(`wasm_optstrres_rows_make2=${optStrResRowsMake2Text}`);
e.octo_free(optStrResRowsMake2.ptr);
e.octo_free(optStrResRowsMake2Out);

// Asymmetric Result[Option[Str], Str] / Result[Str, Option[Str]] C ABI values
// and list rows (D373): 32-byte rows with wasm32 layout {i64 result tag,
// i64 option tag, i32 ptr + pad, i64 len}. Plain Str sides always carry option
// tag 0 on output and ignore any incoming option tag.
function showOkpRes(row) {
  if (row[0] === 0) {
    if (row[1] === 0) return `ok:some:${optResRowText(row)}`;
    if (row[1] === 1) return "ok:none";
    return `ok:rawopt:${row[1]},${row[2]},${row[3]}`;
  }
  if (row[0] === 1) {
    if (row[1] === 0) return `err:plain:${optResRowText(row)}`;
    return `err:rawopt:${row[1]},${row[2]},${row[3]}`;
  }
  return `rawtag:${row[0]}`;
}
function showPeRes(row) {
  if (row[0] === 0) {
    if (row[1] === 0) return `ok:plain:${optResRowText(row)}`;
    return `ok:rawopt:${row[1]},${row[2]},${row[3]}`;
  }
  if (row[0] === 1) {
    if (row[1] === 0) return `err:some:${optResRowText(row)}`;
    if (row[1] === 1) return "err:none";
    return `err:rawopt:${row[1]},${row[2]},${row[3]}`;
  }
  return `rawtag:${row[0]}`;
}
function freeActive(ptr) {
  if (ptr !== 0) e.octo_free(ptr);
}

const okpStrResEchoOkSomeOut = e.octo_alloc(32n);
const okpStrResEchoOkSomeStr = allocString("hi");
e.wasm_okpstrres_echo(
  okpStrResEchoOkSomeOut,
  0n,
  0n,
  okpStrResEchoOkSomeStr.ptr,
  BigInt(okpStrResEchoOkSomeStr.len),
);
const okpStrResEchoOkSome = readOptStrRes(okpStrResEchoOkSomeOut);
check(
  okpStrResEchoOkSome[0] === 0 && okpStrResEchoOkSome[1] === 0 &&
    optResRowText(okpStrResEchoOkSome) === "hi",
  `okpstrres echo ok some ${okpStrResEchoOkSome.join(",")}`,
);
console.log(`wasm_okpstrres_echo_ok_some=${okpStrResEchoOkSome[0]}:${okpStrResEchoOkSome[1]},${optResRowText(okpStrResEchoOkSome)},${okpStrResEchoOkSome[3]}`);
e.octo_free(okpStrResEchoOkSome[2]);
e.octo_free(okpStrResEchoOkSomeOut);

const okpStrResEchoOkNoneOut = e.octo_alloc(32n);
e.wasm_okpstrres_echo(okpStrResEchoOkNoneOut, 0n, 9n, 11, 13n);
const okpStrResEchoOkNone = readOptStrRes(okpStrResEchoOkNoneOut);
check(
  okpStrResEchoOkNone.join(",") === "0,1,0,0",
  `okpstrres echo ok none ${okpStrResEchoOkNone}`,
);
console.log(`wasm_okpstrres_echo_ok_none=${okpStrResEchoOkNone.join(",")}`);
e.octo_free(okpStrResEchoOkNoneOut);

const okpStrResEchoErrOut = e.octo_alloc(32n);
const okpStrResEchoErrStr = allocString("oops");
e.wasm_okpstrres_echo(
  okpStrResEchoErrOut,
  5n,
  7n,
  okpStrResEchoErrStr.ptr,
  BigInt(okpStrResEchoErrStr.len),
);
const okpStrResEchoErr = readOptStrRes(okpStrResEchoErrOut);
check(
  okpStrResEchoErr[0] === 1 && okpStrResEchoErr[1] === 0 &&
    optResRowText(okpStrResEchoErr) === "oops",
  `okpstrres echo err plain ${okpStrResEchoErr.join(",")}`,
);
console.log(`wasm_okpstrres_echo_err_plain=${okpStrResEchoErr[0]}:${okpStrResEchoErr[1]},${optResRowText(okpStrResEchoErr)},${okpStrResEchoErr[3]}`);
e.octo_free(okpStrResEchoErr[2]);
e.octo_free(okpStrResEchoErrOut);

const peOptStrResEchoOkOut = e.octo_alloc(32n);
const peOptStrResEchoOkStr = allocString("hi");
e.wasm_peoptstrres_echo(
  peOptStrResEchoOkOut,
  0n,
  7n,
  peOptStrResEchoOkStr.ptr,
  BigInt(peOptStrResEchoOkStr.len),
);
const peOptStrResEchoOk = readOptStrRes(peOptStrResEchoOkOut);
check(
  peOptStrResEchoOk[0] === 0 && peOptStrResEchoOk[1] === 0 &&
    optResRowText(peOptStrResEchoOk) === "hi",
  `peoptstrres echo ok plain ${peOptStrResEchoOk.join(",")}`,
);
console.log(`wasm_peoptstrres_echo_ok_plain=${peOptStrResEchoOk[0]}:${peOptStrResEchoOk[1]},${optResRowText(peOptStrResEchoOk)},${peOptStrResEchoOk[3]}`);
e.octo_free(peOptStrResEchoOk[2]);
e.octo_free(peOptStrResEchoOkOut);

const peOptStrResEchoErrSomeOut = e.octo_alloc(32n);
const peOptStrResEchoErrSomeStr = allocString("oops");
e.wasm_peoptstrres_echo(
  peOptStrResEchoErrSomeOut,
  5n,
  0n,
  peOptStrResEchoErrSomeStr.ptr,
  BigInt(peOptStrResEchoErrSomeStr.len),
);
const peOptStrResEchoErrSome = readOptStrRes(peOptStrResEchoErrSomeOut);
check(
  peOptStrResEchoErrSome[0] === 1 && peOptStrResEchoErrSome[1] === 0 &&
    optResRowText(peOptStrResEchoErrSome) === "oops",
  `peoptstrres echo err some ${peOptStrResEchoErrSome.join(",")}`,
);
console.log(`wasm_peoptstrres_echo_err_some=${peOptStrResEchoErrSome[0]}:${peOptStrResEchoErrSome[1]},${optResRowText(peOptStrResEchoErrSome)},${peOptStrResEchoErrSome[3]}`);
e.octo_free(peOptStrResEchoErrSome[2]);
e.octo_free(peOptStrResEchoErrSomeOut);

const peOptStrResEchoErrNoneOut = e.octo_alloc(32n);
e.wasm_peoptstrres_echo(peOptStrResEchoErrNoneOut, 5n, 9n, 11, 13n);
const peOptStrResEchoErrNone = readOptStrRes(peOptStrResEchoErrNoneOut);
check(
  peOptStrResEchoErrNone.join(",") === "1,1,0,0",
  `peoptstrres echo err none ${peOptStrResEchoErrNone}`,
);
console.log(`wasm_peoptstrres_echo_err_none=${peOptStrResEchoErrNone.join(",")}`);
e.octo_free(peOptStrResEchoErrNoneOut);

const okpStrResMakeOutputs = [];
for (let which = 0; which < 4; which += 1) {
  const out = e.octo_alloc(32n);
  e.wasm_okpstrres_make(out, BigInt(which));
  const row = readOptStrRes(out);
  okpStrResMakeOutputs.push(row);
  console.log(`wasm_okpstrres_make${which}=${showOkpRes(row)}`);
  if (row[0] === 1 || (row[0] === 0 && row[1] === 0)) freeActive(row[2]);
  e.octo_free(out);
}
check(
  okpStrResMakeOutputs.map(showOkpRes).join(";") ===
    "ok:some:made!;ok:none;err:plain:bad?;ok:some:",
  `okpstrres make ${okpStrResMakeOutputs.map(showOkpRes).join(";")}`,
);

const peOptStrResMakeOutputs = [];
for (let which = 0; which < 4; which += 1) {
  const out = e.octo_alloc(32n);
  e.wasm_peoptstrres_make(out, BigInt(which));
  const row = readOptStrRes(out);
  peOptStrResMakeOutputs.push(row);
  console.log(`wasm_peoptstrres_make${which}=${showPeRes(row)}`);
  if (row[0] === 0 || (row[0] === 1 && row[1] === 0)) freeActive(row[2]);
  e.octo_free(out);
}
check(
  peOptStrResMakeOutputs.map(showPeRes).join(";") ===
    "ok:plain:made!;err:some:bad?;err:none;ok:plain:",
  `peoptstrres make ${peOptStrResMakeOutputs.map(showPeRes).join(";")}`,
);

const okpStrResWrapOkOut = e.octo_alloc(32n);
const okpStrResWrapOkStr = allocString("x");
e.wasm_okpstrres_wrap(
  okpStrResWrapOkOut,
  0n,
  0n,
  okpStrResWrapOkStr.ptr,
  BigInt(okpStrResWrapOkStr.len),
);
const okpStrResWrapOk = readOptStrRes(okpStrResWrapOkOut);
check(
  okpStrResWrapOk[0] === 1 && okpStrResWrapOk[1] === 0 &&
    optResRowText(okpStrResWrapOk) === "<x>",
  `okpstrres wrap ok ${okpStrResWrapOk.join(",")}`,
);
console.log(`wasm_okpstrres_wrap_ok=${optResRowText(okpStrResWrapOk)}`);
e.octo_free(okpStrResWrapOk[2]);
e.octo_free(okpStrResWrapOkOut);

const okpStrResWrapNoneOut = e.octo_alloc(32n);
e.wasm_okpstrres_wrap(okpStrResWrapNoneOut, 0n, 9n, 11, 13n);
const okpStrResWrapNone = readOptStrRes(okpStrResWrapNoneOut);
check(
  okpStrResWrapNone[0] === 1 && okpStrResWrapNone[1] === 0 &&
    optResRowText(okpStrResWrapNone) === "none",
  `okpstrres wrap none ${okpStrResWrapNone.join(",")}`,
);
console.log(`wasm_okpstrres_wrap_none=${optResRowText(okpStrResWrapNone)}`);
e.octo_free(okpStrResWrapNone[2]);
e.octo_free(okpStrResWrapNoneOut);

const okpStrResWrapErrOut = e.octo_alloc(32n);
const okpStrResWrapErrStr = allocString("y");
e.wasm_okpstrres_wrap(
  okpStrResWrapErrOut,
  4n,
  0n,
  okpStrResWrapErrStr.ptr,
  BigInt(okpStrResWrapErrStr.len),
);
const okpStrResWrapErr = readOptStrRes(okpStrResWrapErrOut);
check(
  okpStrResWrapErr[0] === 0 && okpStrResWrapErr[1] === 0 &&
    optResRowText(okpStrResWrapErr) === "y?",
  `okpstrres wrap err ${okpStrResWrapErr.join(",")}`,
);
console.log(`wasm_okpstrres_wrap_err=${optResRowText(okpStrResWrapErr)}`);
e.octo_free(okpStrResWrapErr[2]);
e.octo_free(okpStrResWrapErrOut);

const peOptStrResWrapOkOut = e.octo_alloc(32n);
const peOptStrResWrapOkStr = allocString("x");
e.wasm_peoptstrres_wrap(
  peOptStrResWrapOkOut,
  0n,
  0n,
  peOptStrResWrapOkStr.ptr,
  BigInt(peOptStrResWrapOkStr.len),
);
const peOptStrResWrapOk = readOptStrRes(peOptStrResWrapOkOut);
check(
  peOptStrResWrapOk[0] === 1 && peOptStrResWrapOk[1] === 0 &&
    optResRowText(peOptStrResWrapOk) === "<x>",
  `peoptstrres wrap ok ${peOptStrResWrapOk.join(",")}`,
);
console.log(`wasm_peoptstrres_wrap_ok=${optResRowText(peOptStrResWrapOk)}`);
e.octo_free(peOptStrResWrapOk[2]);
e.octo_free(peOptStrResWrapOkOut);

const peOptStrResWrapErrOut = e.octo_alloc(32n);
const peOptStrResWrapErrStr = allocString("y");
e.wasm_peoptstrres_wrap(
  peOptStrResWrapErrOut,
  4n,
  0n,
  peOptStrResWrapErrStr.ptr,
  BigInt(peOptStrResWrapErrStr.len),
);
const peOptStrResWrapErr = readOptStrRes(peOptStrResWrapErrOut);
check(
  peOptStrResWrapErr[0] === 0 && peOptStrResWrapErr[1] === 0 &&
    optResRowText(peOptStrResWrapErr) === "y?",
  `peoptstrres wrap err ${peOptStrResWrapErr.join(",")}`,
);
console.log(`wasm_peoptstrres_wrap_err=${optResRowText(peOptStrResWrapErr)}`);
e.octo_free(peOptStrResWrapErr[2]);
e.octo_free(peOptStrResWrapErrOut);

const peOptStrResWrapNoneOut = e.octo_alloc(32n);
e.wasm_peoptstrres_wrap(peOptStrResWrapNoneOut, 4n, 9n, 11, 13n);
const peOptStrResWrapNone = readOptStrRes(peOptStrResWrapNoneOut);
check(
  peOptStrResWrapNone[0] === 0 && peOptStrResWrapNone[1] === 0 &&
    optResRowText(peOptStrResWrapNone) === "none",
  `peoptstrres wrap none ${peOptStrResWrapNone.join(",")}`,
);
console.log(`wasm_peoptstrres_wrap_none=${optResRowText(peOptStrResWrapNone)}`);
e.octo_free(peOptStrResWrapNone[2]);
e.octo_free(peOptStrResWrapNoneOut);

const okpStrResRowsEchoOut = e.octo_alloc(16n);
const okpStrResRowsEchoStr = allocString("oops");
const okpStrResRowsEchoStr2 = allocString("z");
const okpStrResRowsEchoIn = allocOptStrResRows([
  [0, 0, okpStrResRowsEchoStr.ptr, okpStrResRowsEchoStr.len],
  [0, 9, 11, 13],
  [3, 7, okpStrResRowsEchoStr2.ptr, okpStrResRowsEchoStr2.len],
]);
e.wasm_okpstrres_rows_echo(
  okpStrResRowsEchoOut,
  okpStrResRowsEchoIn.ptr,
  BigInt(okpStrResRowsEchoIn.len),
);
const okpStrResRowsEcho = readOptStrResRows(okpStrResRowsEchoOut);
const okpStrResRowsEchoText = okpStrResRowsEcho.rows
  .map(showOkpRes)
  .join(";");
check(
  okpStrResRowsEchoText === "ok:some:oops;ok:none;err:plain:z",
  `okpstrres rows echo ${okpStrResRowsEchoText}`,
);
console.log(`wasm_okpstrres_rows_echo=${okpStrResRowsEchoText}`);
e.octo_free(okpStrResRowsEcho.rows[0][2]);
e.octo_free(okpStrResRowsEcho.rows[2][2]);
e.octo_free(okpStrResRowsEcho.ptr);
e.octo_free(okpStrResRowsEchoOut);

const peOptStrResRowsEchoOut = e.octo_alloc(16n);
const peOptStrResRowsEchoStr = allocString("oops");
const peOptStrResRowsEchoStr2 = allocString("z");
const peOptStrResRowsEchoIn = allocOptStrResRows([
  [0, 4, peOptStrResRowsEchoStr.ptr, peOptStrResRowsEchoStr.len],
  [3, 0, peOptStrResRowsEchoStr2.ptr, peOptStrResRowsEchoStr2.len],
  [7, 9, 11, 13],
]);
e.wasm_peoptstrres_rows_echo(
  peOptStrResRowsEchoOut,
  peOptStrResRowsEchoIn.ptr,
  BigInt(peOptStrResRowsEchoIn.len),
);
const peOptStrResRowsEcho = readOptStrResRows(peOptStrResRowsEchoOut);
const peOptStrResRowsEchoText = peOptStrResRowsEcho.rows
  .map(showPeRes)
  .join(";");
check(
  peOptStrResRowsEchoText === "ok:plain:oops;err:some:z;err:none",
  `peoptstrres rows echo ${peOptStrResRowsEchoText}`,
);
console.log(`wasm_peoptstrres_rows_echo=${peOptStrResRowsEchoText}`);
e.octo_free(peOptStrResRowsEcho.rows[0][2]);
e.octo_free(peOptStrResRowsEcho.rows[1][2]);
e.octo_free(peOptStrResRowsEcho.ptr);
e.octo_free(peOptStrResRowsEchoOut);

const okpStrResRowsMake0Out = e.octo_alloc(16n);
e.wasm_okpstrres_rows_make(okpStrResRowsMake0Out, 0n);
const okpStrResRowsMake0 = readOptStrResRows(okpStrResRowsMake0Out);
const okpStrResRowsMake0Text = okpStrResRowsMake0.rows
  .map(showOkpRes)
  .join(";");
check(
  okpStrResRowsMake0Text === "ok:some:ab;ok:none;err:plain:cd",
  `okpstrres rows make0 ${okpStrResRowsMake0Text}`,
);
console.log(`wasm_okpstrres_rows_make0=${okpStrResRowsMake0Text}`);
e.octo_free(okpStrResRowsMake0.rows[0][2]);
e.octo_free(okpStrResRowsMake0.rows[2][2]);
e.octo_free(okpStrResRowsMake0.ptr);
e.octo_free(okpStrResRowsMake0Out);

const okpStrResRowsMake1Out = e.octo_alloc(16n);
e.wasm_okpstrres_rows_make(okpStrResRowsMake1Out, 1n);
const okpStrResRowsMake1 = readOptStrResRows(okpStrResRowsMake1Out);
check(
  okpStrResRowsMake1.len === 0,
  `okpstrres rows make1 ${okpStrResRowsMake1.len}`,
);
console.log(`wasm_okpstrres_rows_make1=${okpStrResRowsMake1.len}`);
if (okpStrResRowsMake1.ptr !== 0) e.octo_free(okpStrResRowsMake1.ptr);
e.octo_free(okpStrResRowsMake1Out);

const okpStrResRowsMake2Out = e.octo_alloc(16n);
e.wasm_okpstrres_rows_make(okpStrResRowsMake2Out, 2n);
const okpStrResRowsMake2 = readOptStrResRows(okpStrResRowsMake2Out);
const okpStrResRowsMake2Text = okpStrResRowsMake2.rows
  .map(showOkpRes)
  .join(";");
check(
  okpStrResRowsMake2Text === "err:plain:z",
  `okpstrres rows make2 ${okpStrResRowsMake2Text}`,
);
console.log(`wasm_okpstrres_rows_make2=${okpStrResRowsMake2Text}`);
e.octo_free(okpStrResRowsMake2.rows[0][2]);
e.octo_free(okpStrResRowsMake2.ptr);
e.octo_free(okpStrResRowsMake2Out);

const peOptStrResRowsMake0Out = e.octo_alloc(16n);
e.wasm_peoptstrres_rows_make(peOptStrResRowsMake0Out, 0n);
const peOptStrResRowsMake0 = readOptStrResRows(peOptStrResRowsMake0Out);
const peOptStrResRowsMake0Text = peOptStrResRowsMake0.rows
  .map(showPeRes)
  .join(";");
check(
  peOptStrResRowsMake0Text === "ok:plain:ab;err:some:cd;err:none",
  `peoptstrres rows make0 ${peOptStrResRowsMake0Text}`,
);
console.log(`wasm_peoptstrres_rows_make0=${peOptStrResRowsMake0Text}`);
e.octo_free(peOptStrResRowsMake0.rows[0][2]);
e.octo_free(peOptStrResRowsMake0.rows[1][2]);
e.octo_free(peOptStrResRowsMake0.ptr);
e.octo_free(peOptStrResRowsMake0Out);

const peOptStrResRowsMake1Out = e.octo_alloc(16n);
e.wasm_peoptstrres_rows_make(peOptStrResRowsMake1Out, 1n);
const peOptStrResRowsMake1 = readOptStrResRows(peOptStrResRowsMake1Out);
check(
  peOptStrResRowsMake1.len === 0,
  `peoptstrres rows make1 ${peOptStrResRowsMake1.len}`,
);
console.log(`wasm_peoptstrres_rows_make1=${peOptStrResRowsMake1.len}`);
if (peOptStrResRowsMake1.ptr !== 0) e.octo_free(peOptStrResRowsMake1.ptr);
e.octo_free(peOptStrResRowsMake1Out);

const peOptStrResRowsMake2Out = e.octo_alloc(16n);
e.wasm_peoptstrres_rows_make(peOptStrResRowsMake2Out, 2n);
const peOptStrResRowsMake2 = readOptStrResRows(peOptStrResRowsMake2Out);
const peOptStrResRowsMake2Text = peOptStrResRowsMake2.rows
  .map(showPeRes)
  .join(";");
check(
  peOptStrResRowsMake2Text === "ok:plain:z",
  `peoptstrres rows make2 ${peOptStrResRowsMake2Text}`,
);
console.log(`wasm_peoptstrres_rows_make2=${peOptStrResRowsMake2Text}`);
e.octo_free(peOptStrResRowsMake2.rows[0][2]);
e.octo_free(peOptStrResRowsMake2.ptr);
e.octo_free(peOptStrResRowsMake2Out);

// Option[Result[Option[Str], ...]] C ABI values and list rows (D374): 40-byte
// rows with wasm32 layout {i64 outer tag, i64 result tag, i64 option tag,
// i32 ptr + pad, i64 len}. Outer tag 0 is Some; nonzero tags normalize to 1
// and zero the inner result. Result tag 0 is Ok; nonzero normalizes to 1.
// Plain Str sides carry option tag 0 on output and ignore incoming tags.
function readOptOptResOpt(out) {
  const base = Number(out);
  return [
    Number(dv().getBigInt64(base, true)),
    Number(dv().getBigInt64(base + 8, true)),
    Number(dv().getBigInt64(base + 16, true)),
    dv().getInt32(base + 24, true),
    Number(dv().getBigInt64(base + 32, true)),
  ];
}
function readOptOptResOptRows(out) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 40;
    rows.push([
      Number(dv().getBigInt64(base, true)),
      Number(dv().getBigInt64(base + 8, true)),
      Number(dv().getBigInt64(base + 16, true)),
      dv().getInt32(base + 24, true),
      Number(dv().getBigInt64(base + 32, true)),
    ]);
  }
  return { ...list, rows };
}
function allocOptOptResOptRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 40));
  rows.forEach((row, index) => {
    const base = ptr + index * 40;
    dv().setBigInt64(base, BigInt(row[0]), true);
    dv().setBigInt64(base + 8, BigInt(row[1]), true);
    dv().setBigInt64(base + 16, BigInt(row[2]), true);
    dv().setInt32(base + 24, row[3], true);
    dv().setBigInt64(base + 32, BigInt(row[4]), true);
  });
  return { ptr, len: rows.length };
}
function optOptResText(row) {
  return row[4] === 0
    ? ""
    : decoder.decode(new Uint8Array(e.memory.buffer, row[3], row[4]));
}
function showOptOptResSym(row) {
  if (row[0] !== 0) return "none";
  if (row[1] === 0) {
    return row[2] === 0
      ? `some:ok:some:${optOptResText(row)}`
      : "some:ok:none";
  }
  if (row[1] === 1) {
    return row[2] === 0
      ? `some:err:some:${optOptResText(row)}`
      : "some:err:none";
  }
  return `some:rawres:${row[1]}`;
}
function showOptOkpRes(row) {
  if (row[0] !== 0) return "none";
  if (row[1] === 0) {
    if (row[2] === 0) return `some:ok:some:${optOptResText(row)}`;
    if (row[2] === 1) return "some:ok:none";
    return `some:ok:rawopt:${row[2]}`;
  }
  if (row[1] === 1) {
    return row[2] === 0
      ? `some:err:plain:${optOptResText(row)}`
      : `some:err:rawopt:${row[2]}`;
  }
  return `some:rawres:${row[1]}`;
}
function showOptPeOptRes(row) {
  if (row[0] !== 0) return "none";
  if (row[1] === 0) {
    return row[2] === 0
      ? `some:ok:plain:${optOptResText(row)}`
      : `some:ok:rawopt:${row[2]}`;
  }
  if (row[1] === 1) {
    if (row[2] === 0) return `some:err:some:${optOptResText(row)}`;
    if (row[2] === 1) return "some:err:none";
    return `some:err:rawopt:${row[2]}`;
  }
  return `some:rawres:${row[1]}`;
}
function echoOptOptResCase(label, name, input, show, expected, tags, expectedLen) {
  const out = e.octo_alloc(40n);
  e[name](out, input[0], input[1], input[2], input[3], input[4]);
  const row = readOptOptResOpt(out);
  const tagText = `${row[0]}:${row[1]}:${row[2]}`;
  check(
    show(row) === expected && tagText === tags && row[4] === expectedLen,
    `${label} ${tagText},${show(row)},${row[4]}`,
  );
  console.log(`wasm_${label}=${tagText},${show(row)},${row[4]}`);
  freeActive(row[3]);
  e.octo_free(out);
}
function echoOptOptResRowsCase(label, name, inputRows, show, expected, activeRows) {
  const out = e.octo_alloc(16n);
  const input = allocOptOptResOptRows(inputRows);
  e[name](out, input.ptr, BigInt(input.len));
  const result = readOptOptResOptRows(out);
  const text = result.rows.map(show).join(";");
  check(text === expected, `${label} ${text}`);
  console.log(`wasm_${label}=${text}`);
  for (const index of activeRows) freeActive(result.rows[index][3]);
  freeActive(result.ptr);
  e.octo_free(out);
}

const optOptStrEchoHi = allocString("hi");
echoOptOptResCase(
  "optoptstrres_echo_some_ok_some",
  "wasm_optoptstrres_echo",
  [0n, 0n, 0n, optOptStrEchoHi.ptr, 2n],
  showOptOptResSym,
  "some:ok:some:hi",
  "0:0:0",
  2,
);
echoOptOptResCase(
  "optoptstrres_echo_some_ok_none",
  "wasm_optoptstrres_echo",
  [0n, 0n, 5n, 11, 13n],
  showOptOptResSym,
  "some:ok:none",
  "0:0:1",
  0,
);
const optOptStrEchoOops = allocString("oops");
echoOptOptResCase(
  "optoptstrres_echo_some_err_some",
  "wasm_optoptstrres_echo",
  [0n, 5n, 0n, optOptStrEchoOops.ptr, 4n],
  showOptOptResSym,
  "some:err:some:oops",
  "0:1:0",
  4,
);
echoOptOptResCase(
  "optoptstrres_echo_some_err_none",
  "wasm_optoptstrres_echo",
  [0n, 4n, 7n, 11, 13n],
  showOptOptResSym,
  "some:err:none",
  "0:1:1",
  0,
);
echoOptOptResCase(
  "optoptstrres_echo_none",
  "wasm_optoptstrres_echo",
  [3n, 4n, 7n, 11, 13n],
  showOptOptResSym,
  "none",
  "1:0:0",
  0,
);
for (const [which, expected, tags, len] of [
  [0, "some:ok:some:made!", "0:0:0", 5],
  [1, "some:ok:none", "0:0:1", 0],
  [2, "some:err:some:bad?", "0:1:0", 4],
  [3, "some:err:none", "0:1:1", 0],
  [4, "none", "1:0:0", 0],
  [5, "some:ok:some:", "0:0:0", 0],
]) {
  const out = e.octo_alloc(40n);
  e.wasm_optoptstrres_make(out, BigInt(which));
  const row = readOptOptResOpt(out);
  const tagText = `${row[0]}:${row[1]}:${row[2]}`;
  check(
    showOptOptResSym(row) === expected && tagText === tags && row[4] === len,
    `optoptstrres make${which} ${tagText},${showOptOptResSym(row)},${row[4]}`,
  );
  console.log(
    `wasm_optoptstrres_make${which}=${tagText},${showOptOptResSym(row)},${row[4]}`,
  );
  freeActive(row[3]);
  e.octo_free(out);
}
const optOptStrWrapX = allocString("x");
echoOptOptResCase(
  "optoptstrres_wrap_ok_some",
  "wasm_optoptstrres_wrap",
  [0n, 0n, 0n, optOptStrWrapX.ptr, 1n],
  showOptOptResSym,
  "some:err:some:<x>",
  "0:1:0",
  3,
);
echoOptOptResCase(
  "optoptstrres_wrap_ok_none",
  "wasm_optoptstrres_wrap",
  [0n, 0n, 9n, 11, 13n],
  showOptOptResSym,
  "some:err:none",
  "0:1:1",
  0,
);
const optOptStrWrapY = allocString("y");
echoOptOptResCase(
  "optoptstrres_wrap_err_some",
  "wasm_optoptstrres_wrap",
  [0n, 4n, 0n, optOptStrWrapY.ptr, 1n],
  showOptOptResSym,
  "some:ok:some:y?",
  "0:0:0",
  2,
);
echoOptOptResCase(
  "optoptstrres_wrap_err_none",
  "wasm_optoptstrres_wrap",
  [0n, 4n, 9n, 11, 13n],
  showOptOptResSym,
  "some:ok:none",
  "0:0:1",
  0,
);
echoOptOptResCase(
  "optoptstrres_wrap_none",
  "wasm_optoptstrres_wrap",
  [3n, 4n, 9n, 11, 13n],
  showOptOptResSym,
  "none",
  "1:0:0",
  0,
);
const optOptStrRowsOops = allocString("oops");
const optOptStrRowsZ = allocString("z");
echoOptOptResRowsCase(
  "optoptstrres_rows_echo",
  "wasm_optoptstrres_rows_echo",
  [
    [0, 0, 0, optOptStrRowsOops.ptr, optOptStrRowsOops.len],
    [0, 0, 5, 11, 13],
    [0, 9, 0, optOptStrRowsZ.ptr, optOptStrRowsZ.len],
    [0, 4, 7, 11, 13],
    [3, 5, 7, 11, 13],
  ],
  showOptOptResSym,
  "some:ok:some:oops;some:ok:none;some:err:some:z;some:err:none;none",
  [0, 2],
);
for (const [which, expected, active] of [
  [0, "some:ok:some:ab;some:ok:none;some:err:some:cd;some:err:none;none", [0, 2]],
  [1, "", []],
  [2, "none", []],
]) {
  const out = e.octo_alloc(16n);
  e.wasm_optoptstrres_rows_make(out, BigInt(which));
  const result = readOptOptResOptRows(out);
  const text = result.rows.map(showOptOptResSym).join(";");
  check(text === expected, `optoptstrres rows make${which} ${text}`);
  if (which !== 1) console.log(`wasm_optoptstrres_rows_make${which}=${text}`);
  if (which === 0) {
    check(
      result.rows
        .map((row) => `${row[0]}:${row[1]}:${row[2]}`)
        .join(";") === "0:0:0;0:0:1;0:1:0;0:1:1;1:0:0",
      `optoptstrres rows make0 tags`,
    );
  }
  if (which === 1) {
    check(result.len === 0, `optoptstrres rows make1 ${result.len}`);
    console.log(`wasm_optoptstrres_rows_make1=${result.len}`);
    if (result.ptr !== 0) e.octo_free(result.ptr);
  } else {
    for (const index of active) freeActive(result.rows[index][3]);
    freeActive(result.ptr);
  }
  e.octo_free(out);
}

const optOkpStrEchoHi = allocString("hi");
echoOptOptResCase(
  "optokpstrres_echo_some_ok_some",
  "wasm_optokpstrres_echo",
  [0n, 0n, 0n, optOkpStrEchoHi.ptr, 2n],
  showOptOkpRes,
  "some:ok:some:hi",
  "0:0:0",
  2,
);
echoOptOptResCase(
  "optokpstrres_echo_some_ok_none",
  "wasm_optokpstrres_echo",
  [0n, 0n, 5n, 11, 13n],
  showOptOkpRes,
  "some:ok:none",
  "0:0:1",
  0,
);
const optOkpStrEchoOops = allocString("oops");
echoOptOptResCase(
  "optokpstrres_echo_some_err_plain",
  "wasm_optokpstrres_echo",
  [0n, 5n, 7n, optOkpStrEchoOops.ptr, 4n],
  showOptOkpRes,
  "some:err:plain:oops",
  "0:1:0",
  4,
);
echoOptOptResCase(
  "optokpstrres_echo_none",
  "wasm_optokpstrres_echo",
  [3n, 4n, 7n, 11, 13n],
  showOptOkpRes,
  "none",
  "1:0:0",
  0,
);
for (const [which, expected, tags, len] of [
  [0, "some:ok:some:made!", "0:0:0", 5],
  [1, "some:ok:none", "0:0:1", 0],
  [2, "some:err:plain:bad?", "0:1:0", 4],
  [3, "none", "1:0:0", 0],
  [4, "some:ok:some:", "0:0:0", 0],
]) {
  const out = e.octo_alloc(40n);
  e.wasm_optokpstrres_make(out, BigInt(which));
  const row = readOptOptResOpt(out);
  const tagText = `${row[0]}:${row[1]}:${row[2]}`;
  check(
    showOptOkpRes(row) === expected && tagText === tags && row[4] === len,
    `optokpstrres make${which} ${tagText},${showOptOkpRes(row)},${row[4]}`,
  );
  console.log(
    `wasm_optokpstrres_make${which}=${tagText},${showOptOkpRes(row)},${row[4]}`,
  );
  freeActive(row[3]);
  e.octo_free(out);
}
const optOkpStrWrapX = allocString("x");
echoOptOptResCase(
  "optokpstrres_wrap_ok_some",
  "wasm_optokpstrres_wrap",
  [0n, 0n, 0n, optOkpStrWrapX.ptr, 1n],
  showOptOkpRes,
  "some:err:plain:<x>",
  "0:1:0",
  3,
);
echoOptOptResCase(
  "optokpstrres_wrap_ok_none",
  "wasm_optokpstrres_wrap",
  [0n, 0n, 9n, 11, 13n],
  showOptOkpRes,
  "some:err:plain:none",
  "0:1:0",
  4,
);
const optOkpStrWrapY = allocString("y");
echoOptOptResCase(
  "optokpstrres_wrap_err_plain",
  "wasm_optokpstrres_wrap",
  [0n, 4n, 7n, optOkpStrWrapY.ptr, 1n],
  showOptOkpRes,
  "some:ok:some:y?",
  "0:0:0",
  2,
);
echoOptOptResCase(
  "optokpstrres_wrap_none",
  "wasm_optokpstrres_wrap",
  [3n, 4n, 7n, 11, 13n],
  showOptOkpRes,
  "none",
  "1:0:0",
  0,
);
const optOkpStrRowsOops = allocString("oops");
const optOkpStrRowsZ = allocString("z");
echoOptOptResRowsCase(
  "optokpstrres_rows_echo",
  "wasm_optokpstrres_rows_echo",
  [
    [0, 0, 0, optOkpStrRowsOops.ptr, optOkpStrRowsOops.len],
    [0, 0, 5, 11, 13],
    [0, 5, 7, optOkpStrRowsZ.ptr, optOkpStrRowsZ.len],
    [3, 5, 7, 11, 13],
  ],
  showOptOkpRes,
  "some:ok:some:oops;some:ok:none;some:err:plain:z;none",
  [0, 2],
);
for (const [which, expected, active] of [
  [0, "some:ok:some:ab;some:ok:none;some:err:plain:cd;none", [0, 2]],
  [1, "", []],
  [2, "none", []],
]) {
  const out = e.octo_alloc(16n);
  e.wasm_optokpstrres_rows_make(out, BigInt(which));
  const result = readOptOptResOptRows(out);
  const text = result.rows.map(showOptOkpRes).join(";");
  check(text === expected, `optokpstrres rows make${which} ${text}`);
  if (which !== 1) console.log(`wasm_optokpstrres_rows_make${which}=${text}`);
  if (which === 0) {
    check(
      result.rows
        .map((row) => `${row[0]}:${row[1]}:${row[2]}`)
        .join(";") === "0:0:0;0:0:1;0:1:0;1:0:0",
      `optokpstrres rows make0 tags`,
    );
  }
  if (which === 1) {
    check(result.len === 0, `optokpstrres rows make1 ${result.len}`);
    console.log(`wasm_optokpstrres_rows_make1=${result.len}`);
    if (result.ptr !== 0) e.octo_free(result.ptr);
  } else {
    for (const index of active) freeActive(result.rows[index][3]);
    freeActive(result.ptr);
  }
  e.octo_free(out);
}

const optPeOptStrEchoHi = allocString("hi");
echoOptOptResCase(
  "optpeoptstrres_echo_some_ok_plain",
  "wasm_optpeoptstrres_echo",
  [0n, 0n, 7n, optPeOptStrEchoHi.ptr, 2n],
  showOptPeOptRes,
  "some:ok:plain:hi",
  "0:0:0",
  2,
);
const optPeOptStrEchoOops = allocString("oops");
echoOptOptResCase(
  "optpeoptstrres_echo_some_err_some",
  "wasm_optpeoptstrres_echo",
  [0n, 5n, 0n, optPeOptStrEchoOops.ptr, 4n],
  showOptPeOptRes,
  "some:err:some:oops",
  "0:1:0",
  4,
);
echoOptOptResCase(
  "optpeoptstrres_echo_some_err_none",
  "wasm_optpeoptstrres_echo",
  [0n, 5n, 7n, 11, 13n],
  showOptPeOptRes,
  "some:err:none",
  "0:1:1",
  0,
);
echoOptOptResCase(
  "optpeoptstrres_echo_none",
  "wasm_optpeoptstrres_echo",
  [3n, 4n, 7n, 11, 13n],
  showOptPeOptRes,
  "none",
  "1:0:0",
  0,
);
for (const [which, expected, tags, len] of [
  [0, "some:ok:plain:made!", "0:0:0", 5],
  [1, "some:err:some:bad?", "0:1:0", 4],
  [2, "some:err:none", "0:1:1", 0],
  [3, "none", "1:0:0", 0],
  [4, "some:ok:plain:", "0:0:0", 0],
]) {
  const out = e.octo_alloc(40n);
  e.wasm_optpeoptstrres_make(out, BigInt(which));
  const row = readOptOptResOpt(out);
  const tagText = `${row[0]}:${row[1]}:${row[2]}`;
  check(
    showOptPeOptRes(row) === expected && tagText === tags && row[4] === len,
    `optpeoptstrres make${which} ${tagText},${showOptPeOptRes(row)},${row[4]}`,
  );
  console.log(
    `wasm_optpeoptstrres_make${which}=${tagText},${showOptPeOptRes(row)},${row[4]}`,
  );
  freeActive(row[3]);
  e.octo_free(out);
}
const optPeOptStrWrapX = allocString("x");
echoOptOptResCase(
  "optpeoptstrres_wrap_ok_plain",
  "wasm_optpeoptstrres_wrap",
  [0n, 0n, 7n, optPeOptStrWrapX.ptr, 1n],
  showOptPeOptRes,
  "some:err:some:<x>",
  "0:1:0",
  3,
);
const optPeOptStrWrapY = allocString("y");
echoOptOptResCase(
  "optpeoptstrres_wrap_err_some",
  "wasm_optpeoptstrres_wrap",
  [0n, 4n, 0n, optPeOptStrWrapY.ptr, 1n],
  showOptPeOptRes,
  "some:ok:plain:y?",
  "0:0:0",
  2,
);
echoOptOptResCase(
  "optpeoptstrres_wrap_err_none",
  "wasm_optpeoptstrres_wrap",
  [0n, 4n, 9n, 11, 13n],
  showOptPeOptRes,
  "some:ok:plain:none",
  "0:0:0",
  4,
);
echoOptOptResCase(
  "optpeoptstrres_wrap_none",
  "wasm_optpeoptstrres_wrap",
  [3n, 4n, 9n, 11, 13n],
  showOptPeOptRes,
  "none",
  "1:0:0",
  0,
);
const optPeOptStrRowsOops = allocString("oops");
const optPeOptStrRowsZ = allocString("z");
echoOptOptResRowsCase(
  "optpeoptstrres_rows_echo",
  "wasm_optpeoptstrres_rows_echo",
  [
    [0, 0, 7, optPeOptStrRowsOops.ptr, optPeOptStrRowsOops.len],
    [0, 5, 0, optPeOptStrRowsZ.ptr, optPeOptStrRowsZ.len],
    [0, 5, 7, 11, 13],
    [3, 5, 7, 11, 13],
  ],
  showOptPeOptRes,
  "some:ok:plain:oops;some:err:some:z;some:err:none;none",
  [0, 1],
);
for (const [which, expected, active] of [
  [0, "some:ok:plain:ab;some:err:some:cd;some:err:none;none", [0, 1]],
  [1, "", []],
  [2, "none", []],
]) {
  const out = e.octo_alloc(16n);
  e.wasm_optpeoptstrres_rows_make(out, BigInt(which));
  const result = readOptOptResOptRows(out);
  const text = result.rows.map(showOptPeOptRes).join(";");
  check(text === expected, `optpeoptstrres rows make${which} ${text}`);
  if (which !== 1) console.log(`wasm_optpeoptstrres_rows_make${which}=${text}`);
  if (which === 0) {
    check(
      result.rows
        .map((row) => `${row[0]}:${row[1]}:${row[2]}`)
        .join(";") === "0:0:0;0:1:0;0:1:1;1:0:0",
      `optpeoptstrres rows make0 tags`,
    );
  }
  if (which === 1) {
    check(result.len === 0, `optpeoptstrres rows make1 ${result.len}`);
    console.log(`wasm_optpeoptstrres_rows_make1=${result.len}`);
    if (result.ptr !== 0) e.octo_free(result.ptr);
  } else {
    for (const index of active) freeActive(result.rows[index][3]);
    freeActive(result.ptr);
  }
  e.octo_free(out);
}

// D452: nested affine enum-shaped sides over direct Str/Option[Str] payloads.
function d452ReadStr(words, index) {
  const len = words[index + 1];
  if (len === 0) return "";
  return decoder.decode(new Uint8Array(e.memory.buffer, words[index], len));
}
function d452EchoCheck(label, name, input, words, show, expected, tagFn, tags, lenIndex, expectedLen) {
  const out = e.octo_alloc(BigInt(words * 8));
  e[name](out, ...input.map((value) => BigInt(value)));
  const row = readCWordsRow(out, words);
  const tagText = tagFn(row);
  check(
    show(row) === expected && tagText === tags && row[lenIndex] === expectedLen,
    `${label} ${tagText},${show(row)},${row[lenIndex]}`,
  );
  console.log(`wasm_${label}=${tagText},${show(row)},${row[lenIndex]}`);
  const freeIndex = show.freeWord ? show.freeWord(row) : (words === 6 ? 4 : 3);
  if (freeIndex >= 0) freeActive(row[freeIndex]);
  e.octo_free(out);
}
function d452ReadFixedRows(out, words) {
  const list = readCList(out);
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * words * 8;
    rows.push(
      Array.from({ length: words }, (_, word) =>
        Number(dv().getBigInt64(base + word * 8, true)),
      ),
    );
  }
  return { ...list, rows };
}
function d452AllocFixedRows(rows, words) {
  const ptr = e.octo_alloc(BigInt(rows.length * words * 8));
  rows.forEach((row, index) => {
    row.forEach((value, word) => {
      dv().setBigInt64(ptr + index * words * 8 + word * 8, BigInt(value), true);
    });
  });
  return ptr;
}
function d452RowsEchoCheck(label, name, inputRows, words, show, expected, tagFn, tags, active, ptrIndex) {
  const out = e.octo_alloc(16n);
  const ptr = d452AllocFixedRows(inputRows, words);
  e[name](out, ptr, BigInt(inputRows.length));
  const result = d452ReadFixedRows(out, words);
  const text = result.rows.map(show).join(";");
  const tagText = result.rows.map(tagFn).join(";");
  check(text === expected && tagText === tags, `${label} ${tagText},${text}`);
  console.log(`wasm_${label}=${text}`);
  for (const index of active) freeActive(result.rows[index][ptrIndex]);
  freeActive(result.ptr);
  e.octo_free(out);
}
function d452RowsMakeCheck(label, name, which, words, show, expected, tagFn, tags, active, ptrIndex) {
  const out = e.octo_alloc(16n);
  e[name](out, BigInt(which));
  const result = d452ReadFixedRows(out, words);
  const text = result.rows.map(show).join(";");
  const tagText = result.rows.map(tagFn).join(";");
  check(text === expected && tagText === tags, `${label} ${tagText},${text}`);
  if (which !== 1) console.log(`wasm_${label}=${text}`);
  if (which === 1) {
    check(result.len === 0, `${label} len ${result.len}`);
    console.log(`wasm_${label}_len=${result.len}`);
    if (result.ptr !== 0) e.octo_free(result.ptr);
  } else {
    for (const index of active) freeActive(result.rows[index][ptrIndex]);
    freeActive(result.ptr);
  }
  e.octo_free(out);
}

// Option[Option[Result[Str, Str]]] (5 words): outer opt, inner opt, res tag,
// ptr, len.
function d452ShowOpt2StrRes(w) {
  if (w[0] !== 0) return "none";
  if (w[1] !== 0) return "some:none";
  if (w[2] === 0) return `some:some:ok:${d452ReadStr(w, 3)}`;
  if (w[2] === 1) return `some:some:err:${d452ReadStr(w, 3)}`;
  return `some:some:rawres:${w[2]}`;
}
const d452Opt2StrResTags = (w) => `${w[0]}:${w[1]}:${w[2]}`;
const aEchoHi = allocString("hi");
d452EchoCheck(
  "opt2strres_echo_some_ok",
  "wasm_opt2strres_echo",
  [0, 0, 0, aEchoHi.ptr, aEchoHi.len],
  5,
  d452ShowOpt2StrRes,
  "some:some:ok:hi",
  d452Opt2StrResTags,
  "0:0:0",
  4,
  2,
);
const aEchoRaw = allocString("q");
d452EchoCheck(
  "opt2strres_echo_raw_res_tag",
  "wasm_opt2strres_echo",
  [0, 0, 5, aEchoRaw.ptr, aEchoRaw.len],
  5,
  d452ShowOpt2StrRes,
  "some:some:err:q",
  d452Opt2StrResTags,
  "0:0:1",
  4,
  1,
);
const aEchoOops = allocString("oops");
d452EchoCheck(
  "opt2strres_echo_some_err",
  "wasm_opt2strres_echo",
  [0, 0, 1, aEchoOops.ptr, aEchoOops.len],
  5,
  d452ShowOpt2StrRes,
  "some:some:err:oops",
  d452Opt2StrResTags,
  "0:0:1",
  4,
  4,
);
d452EchoCheck(
  "opt2strres_echo_inner_none",
  "wasm_opt2strres_echo",
  [0, 4, 0, 11, 13],
  5,
  d452ShowOpt2StrRes,
  "some:none",
  d452Opt2StrResTags,
  "0:1:0",
  4,
  0,
);
d452EchoCheck(
  "opt2strres_echo_none",
  "wasm_opt2strres_echo",
  [3, 0, 0, 11, 13],
  5,
  d452ShowOpt2StrRes,
  "none",
  d452Opt2StrResTags,
  "1:0:0",
  4,
  0,
);
for (const [which, expected, tags, len] of [
  [0, "some:some:ok:made!", "0:0:0", 5],
  [1, "some:some:err:bad?", "0:0:1", 4],
  [2, "some:none", "0:1:0", 0],
  [3, "none", "1:0:0", 0],
  [4, "some:some:ok:", "0:0:0", 0],
]) {
  d452EchoCheck(
    `opt2strres_make${which}`,
    "wasm_opt2strres_make",
    [which],
    5,
    d452ShowOpt2StrRes,
    expected,
    d452Opt2StrResTags,
    tags,
    4,
    len,
  );
}
const aWrapX = allocString("x");
d452EchoCheck(
  "opt2strres_wrap_ok",
  "wasm_opt2strres_wrap",
  [0, 0, 0, aWrapX.ptr, aWrapX.len],
  5,
  d452ShowOpt2StrRes,
  "some:some:err:<x>",
  d452Opt2StrResTags,
  "0:0:1",
  4,
  3,
);
const aWrapY = allocString("y");
d452EchoCheck(
  "opt2strres_wrap_err",
  "wasm_opt2strres_wrap",
  [0, 0, 1, aWrapY.ptr, aWrapY.len],
  5,
  d452ShowOpt2StrRes,
  "some:some:ok:y?",
  d452Opt2StrResTags,
  "0:0:0",
  4,
  2,
);
d452EchoCheck(
  "opt2strres_wrap_inner_none",
  "wasm_opt2strres_wrap",
  [0, 1, 0, 11, 13],
  5,
  d452ShowOpt2StrRes,
  "some:none",
  d452Opt2StrResTags,
  "0:1:0",
  4,
  0,
);
d452EchoCheck(
  "opt2strres_wrap_none",
  "wasm_opt2strres_wrap",
  [1, 0, 0, 11, 13],
  5,
  d452ShowOpt2StrRes,
  "none",
  d452Opt2StrResTags,
  "1:0:0",
  4,
  0,
);
const aRowsOops = allocString("oops");
const aRowsZ = allocString("z");
const aRowsRaw = allocString("w");
d452RowsEchoCheck(
  "opt2strres_rows_echo",
  "wasm_opt2strres_rows_echo",
  [
    [0, 0, 0, aRowsOops.ptr, aRowsOops.len],
    [0, 0, 5, aRowsRaw.ptr, aRowsRaw.len],
    [0, 4, 0, 11, 13],
    [3, 0, 0, 11, 13],
  ],
  5,
  d452ShowOpt2StrRes,
  "some:some:ok:oops;some:some:err:w;some:none;none",
  d452Opt2StrResTags,
  "0:0:0;0:0:1;0:1:0;1:0:0",
  [0, 1],
  3,
);
d452RowsEchoCheck(
  "opt2strres_rows_echo_err",
  "wasm_opt2strres_rows_echo",
  [[0, 0, 1, aRowsZ.ptr, aRowsZ.len]],
  5,
  d452ShowOpt2StrRes,
  "some:some:err:z",
  d452Opt2StrResTags,
  "0:0:1",
  [0],
  3,
);
for (const [which, expected, tags, active] of [
  [
    0,
    "some:some:ok:ab;some:some:err:cd;some:none;none",
    "0:0:0;0:0:1;0:1:0;1:0:0",
    [0, 1],
  ],
  [1, "", "", []],
  [2, "none", "1:0:0", []],
]) {
  d452RowsMakeCheck(
    `opt2strres_rows_make${which}`,
    "wasm_opt2strres_rows_make",
    which,
    5,
    d452ShowOpt2StrRes,
    expected,
    d452Opt2StrResTags,
    tags,
    active,
    3,
  );
}

// Option[Option[Result[Int, Str]]] (5 words): opt, opt, res tag, word0, word1.
function d452ShowOpt2MixedRes(w) {
  if (w[0] !== 0) return "none";
  if (w[1] !== 0) return "some:none";
  if (w[2] === 0) return `some:some:ok:${w[3]}`;
  if (w[2] === 1) return `some:some:err:${d452ReadStr(w, 3)}`;
  return `some:some:rawres:${w[2]}`;
}
d452ShowOpt2MixedRes.freeWord = (w) => (w[0] === 0 && w[2] === 1 ? 3 : -1);
const d452Opt2MixedTags = (w) => `${w[0]}:${w[1]}:${w[2]}`;
d452EchoCheck(
  "opt2mixedres_echo_ok",
  "wasm_opt2mixedres_echo",
  [0, 0, 0, 42, 77],
  5,
  d452ShowOpt2MixedRes,
  "some:some:ok:42",
  d452Opt2MixedTags,
  "0:0:0",
  4,
  0,
);
const bEchoS = allocString("oops");
d452EchoCheck(
  "opt2mixedres_echo_err",
  "wasm_opt2mixedres_echo",
  [0, 0, 1, bEchoS.ptr, bEchoS.len],
  5,
  d452ShowOpt2MixedRes,
  "some:some:err:oops",
  d452Opt2MixedTags,
  "0:0:1",
  4,
  4,
);
const bEchoRaw = allocString("q");
d452EchoCheck(
  "opt2mixedres_echo_raw_res_tag",
  "wasm_opt2mixedres_echo",
  [0, 0, 9, bEchoRaw.ptr, bEchoRaw.len],
  5,
  d452ShowOpt2MixedRes,
  "some:some:err:q",
  d452Opt2MixedTags,
  "0:0:1",
  4,
  1,
);
d452EchoCheck(
  "opt2mixedres_echo_inner_none",
  "wasm_opt2mixedres_echo",
  [0, 6, 0, 11, 13],
  5,
  d452ShowOpt2MixedRes,
  "some:none",
  d452Opt2MixedTags,
  "0:1:0",
  4,
  0,
);
d452EchoCheck(
  "opt2mixedres_echo_none",
  "wasm_opt2mixedres_echo",
  [3, 0, 0, 11, 13],
  5,
  d452ShowOpt2MixedRes,
  "none",
  d452Opt2MixedTags,
  "1:0:0",
  4,
  0,
);
for (const [which, expected, tags, len] of [
  [0, "some:some:ok:42", "0:0:0", 0],
  [1, "some:some:err:bad?", "0:0:1", 4],
  [2, "some:none", "0:1:0", 0],
  [3, "some:some:ok:-7", "0:0:0", 0],
  [4, "none", "1:0:0", 0],
]) {
  d452EchoCheck(
    `opt2mixedres_make${which}`,
    "wasm_opt2mixedres_make",
    [which],
    5,
    d452ShowOpt2MixedRes,
    expected,
    d452Opt2MixedTags,
    tags,
    4,
    len,
  );
}
d452EchoCheck(
  "opt2mixedres_wrap_pos",
  "wasm_opt2mixedres_wrap",
  [0, 0, 0, 5, 9],
  5,
  d452ShowOpt2MixedRes,
  "some:some:err:pos",
  d452Opt2MixedTags,
  "0:0:1",
  4,
  3,
);
d452EchoCheck(
  "opt2mixedres_wrap_neg",
  "wasm_opt2mixedres_wrap",
  [0, 0, 0, 0, 9],
  5,
  d452ShowOpt2MixedRes,
  "some:some:err:neg",
  d452Opt2MixedTags,
  "0:0:1",
  4,
  3,
);
const bWrapS = allocString("z");
d452EchoCheck(
  "opt2mixedres_wrap_err",
  "wasm_opt2mixedres_wrap",
  [0, 0, 1, bWrapS.ptr, bWrapS.len],
  5,
  d452ShowOpt2MixedRes,
  "some:some:ok:7",
  d452Opt2MixedTags,
  "0:0:0",
  4,
  0,
);
d452EchoCheck(
  "opt2mixedres_wrap_inner_none",
  "wasm_opt2mixedres_wrap",
  [0, 1, 0, 0, 0],
  5,
  d452ShowOpt2MixedRes,
  "some:none",
  d452Opt2MixedTags,
  "0:1:0",
  4,
  0,
);
d452EchoCheck(
  "opt2mixedres_wrap_none",
  "wasm_opt2mixedres_wrap",
  [1, 0, 0, 0, 0],
  5,
  d452ShowOpt2MixedRes,
  "none",
  d452Opt2MixedTags,
  "1:0:0",
  4,
  0,
);
const bRowsOops = allocString("oops");
d452RowsEchoCheck(
  "opt2mixedres_rows_echo",
  "wasm_opt2mixedres_rows_echo",
  [
    [0, 0, 0, 11, 0],
    [0, 0, 1, bRowsOops.ptr, bRowsOops.len],
    [0, 4, 0, 11, 13],
    [3, 0, 0, 11, 13],
  ],
  5,
  d452ShowOpt2MixedRes,
  "some:some:ok:11;some:some:err:oops;some:none;none",
  d452Opt2MixedTags,
  "0:0:0;0:0:1;0:1:0;1:0:0",
  [1],
  3,
);
for (const [which, expected, tags, active] of [
  [
    0,
    "some:some:ok:11;some:some:err:ef;some:none;none",
    "0:0:0;0:0:1;0:1:0;1:0:0",
    [1],
  ],
  [1, "", "", []],
  [2, "none", "1:0:0", []],
]) {
  d452RowsMakeCheck(
    `opt2mixedres_rows_make${which}`,
    "wasm_opt2mixedres_rows_make",
    which,
    5,
    d452ShowOpt2MixedRes,
    expected,
    d452Opt2MixedTags,
    tags,
    active,
    3,
  );
}

// Option[Option[Result[Option[Str], Str]]] (6 words): opt, opt, res tag,
// option tag, ptr, len.
function d452ShowOpt2OptStrRes(w) {
  if (w[0] !== 0) return "none";
  if (w[1] !== 0) return "some:none";
  if (w[2] === 0) {
    if (w[3] === 0) return `some:some:ok:some:${d452ReadStr(w, 4)}`;
    if (w[3] === 1) return "some:some:ok:none";
    return `some:some:ok:rawopt:${w[3]}`;
  }
  if (w[2] === 1) {
    if (w[3] === 0) return `some:some:err:${d452ReadStr(w, 4)}`;
    return `some:some:err:rawopt:${w[3]}`;
  }
  return `some:some:rawres:${w[2]}`;
}
const d452Opt2OptStrTags = (w) => `${w[0]}:${w[1]}:${w[2]}:${w[3]}`;
const cEchoHi = allocString("hi");
d452EchoCheck(
  "opt2optstrres_echo_ok_some",
  "wasm_opt2optstrres_echo",
  [0, 0, 0, 0, cEchoHi.ptr, cEchoHi.len],
  6,
  d452ShowOpt2OptStrRes,
  "some:some:ok:some:hi",
  d452Opt2OptStrTags,
  "0:0:0:0",
  5,
  2,
);
d452EchoCheck(
  "opt2optstrres_echo_ok_none",
  "wasm_opt2optstrres_echo",
  [0, 0, 0, 5, 11, 13],
  6,
  d452ShowOpt2OptStrRes,
  "some:some:ok:none",
  d452Opt2OptStrTags,
  "0:0:0:1",
  5,
  0,
);
const cEchoOops = allocString("oops");
d452EchoCheck(
  "opt2optstrres_echo_err_plain",
  "wasm_opt2optstrres_echo",
  [0, 0, 1, 7, cEchoOops.ptr, cEchoOops.len],
  6,
  d452ShowOpt2OptStrRes,
  "some:some:err:oops",
  d452Opt2OptStrTags,
  "0:0:1:0",
  5,
  4,
);
d452EchoCheck(
  "opt2optstrres_echo_inner_none",
  "wasm_opt2optstrres_echo",
  [0, 4, 0, 0, 11, 13],
  6,
  d452ShowOpt2OptStrRes,
  "some:none",
  d452Opt2OptStrTags,
  "0:1:0:0",
  5,
  0,
);
d452EchoCheck(
  "opt2optstrres_echo_none",
  "wasm_opt2optstrres_echo",
  [3, 0, 0, 0, 11, 13],
  6,
  d452ShowOpt2OptStrRes,
  "none",
  d452Opt2OptStrTags,
  "1:0:0:0",
  5,
  0,
);
for (const [which, expected, tags, len] of [
  [0, "some:some:ok:some:made!", "0:0:0:0", 5],
  [1, "some:some:ok:none", "0:0:0:1", 0],
  [2, "some:some:err:bad?", "0:0:1:0", 4],
  [3, "some:none", "0:1:0:0", 0],
  [4, "none", "1:0:0:0", 0],
  [5, "some:some:ok:some:", "0:0:0:0", 0],
]) {
  d452EchoCheck(
    `opt2optstrres_make${which}`,
    "wasm_opt2optstrres_make",
    [which],
    6,
    d452ShowOpt2OptStrRes,
    expected,
    d452Opt2OptStrTags,
    tags,
    5,
    len,
  );
}
const cWrapX = allocString("x");
d452EchoCheck(
  "opt2optstrres_wrap_ok_some",
  "wasm_opt2optstrres_wrap",
  [0, 0, 0, 0, cWrapX.ptr, cWrapX.len],
  6,
  d452ShowOpt2OptStrRes,
  "some:some:err:<x>",
  d452Opt2OptStrTags,
  "0:0:1:0",
  5,
  3,
);
d452EchoCheck(
  "opt2optstrres_wrap_ok_none",
  "wasm_opt2optstrres_wrap",
  [0, 0, 0, 1, 0, 0],
  6,
  d452ShowOpt2OptStrRes,
  "some:some:err:none",
  d452Opt2OptStrTags,
  "0:0:1:0",
  5,
  4,
);
const cWrapY = allocString("y");
d452EchoCheck(
  "opt2optstrres_wrap_err_plain",
  "wasm_opt2optstrres_wrap",
  [0, 0, 1, 0, cWrapY.ptr, cWrapY.len],
  6,
  d452ShowOpt2OptStrRes,
  "some:some:ok:some:y?",
  d452Opt2OptStrTags,
  "0:0:0:0",
  5,
  2,
);
d452EchoCheck(
  "opt2optstrres_wrap_inner_none",
  "wasm_opt2optstrres_wrap",
  [0, 1, 0, 0, 0, 0],
  6,
  d452ShowOpt2OptStrRes,
  "some:none",
  d452Opt2OptStrTags,
  "0:1:0:0",
  5,
  0,
);
d452EchoCheck(
  "opt2optstrres_wrap_none",
  "wasm_opt2optstrres_wrap",
  [1, 0, 0, 0, 0, 0],
  6,
  d452ShowOpt2OptStrRes,
  "none",
  d452Opt2OptStrTags,
  "1:0:0:0",
  5,
  0,
);
const cRowsOops = allocString("oops");
const cRowsZ = allocString("z");
d452RowsEchoCheck(
  "opt2optstrres_rows_echo",
  "wasm_opt2optstrres_rows_echo",
  [
    [0, 0, 0, 0, cRowsOops.ptr, cRowsOops.len],
    [0, 0, 0, 1, 11, 13],
    [0, 0, 1, 7, cRowsZ.ptr, cRowsZ.len],
    [0, 5, 0, 0, 11, 13],
    [3, 0, 0, 0, 11, 13],
  ],
  6,
  d452ShowOpt2OptStrRes,
  "some:some:ok:some:oops;some:some:ok:none;some:some:err:z;some:none;none",
  d452Opt2OptStrTags,
  "0:0:0:0;0:0:0:1;0:0:1:0;0:1:0:0;1:0:0:0",
  [0, 2],
  4,
);
for (const [which, expected, tags, active] of [
  [
    0,
    "some:some:ok:some:ab;some:some:ok:none;some:some:err:cd;some:none;none",
    "0:0:0:0;0:0:0:1;0:0:1:0;0:1:0:0;1:0:0:0",
    [0, 2],
  ],
  [1, "", "", []],
  [2, "none", "1:0:0:0", []],
]) {
  d452RowsMakeCheck(
    `opt2optstrres_rows_make${which}`,
    "wasm_opt2optstrres_rows_make",
    which,
    6,
    d452ShowOpt2OptStrRes,
    expected,
    d452Opt2OptStrTags,
    tags,
    active,
    4,
  );
}

// Option[Result[Result[Int, Str], Result[Int, Str]]] (5 words): opt, res tag,
// inner result tag, word0, word1.
function d452ShowOptRes2MixedRes(w) {
  if (w[0] !== 0) return "none";
  if (w[1] > 1) return `some:rawres:${w[1]}`;
  const outer = w[1] === 0 ? "ok" : "err";
  if (w[2] === 0) return `some:${outer}:ok:${w[3]}`;
  if (w[2] === 1) return `some:${outer}:err:${d452ReadStr(w, 3)}`;
  return `some:${outer}:rawres:${w[2]}`;
}
d452ShowOptRes2MixedRes.freeWord = (w) => (w[0] === 0 && w[2] === 1 ? 3 : -1);
const d452OptRes2MixedTags = (w) => `${w[0]}:${w[1]}:${w[2]}`;
d452EchoCheck(
  "optres2mixedres_echo_ok_ok",
  "wasm_optres2mixedres_echo",
  [0, 0, 0, 7, 9],
  5,
  d452ShowOptRes2MixedRes,
  "some:ok:ok:7",
  d452OptRes2MixedTags,
  "0:0:0",
  4,
  0,
);
const dEchoS = allocString("xy");
d452EchoCheck(
  "optres2mixedres_echo_ok_err",
  "wasm_optres2mixedres_echo",
  [0, 0, 1, dEchoS.ptr, dEchoS.len],
  5,
  d452ShowOptRes2MixedRes,
  "some:ok:err:xy",
  d452OptRes2MixedTags,
  "0:0:1",
  4,
  2,
);
d452EchoCheck(
  "optres2mixedres_echo_raw_outer",
  "wasm_optres2mixedres_echo",
  [0, 5, 0, 11, 99],
  5,
  d452ShowOptRes2MixedRes,
  "some:err:ok:11",
  d452OptRes2MixedTags,
  "0:1:0",
  4,
  0,
);
d452EchoCheck(
  "optres2mixedres_echo_none",
  "wasm_optres2mixedres_echo",
  [3, 5, 9, 11, 13],
  5,
  d452ShowOptRes2MixedRes,
  "none",
  d452OptRes2MixedTags,
  "1:0:0",
  4,
  0,
);
for (const [which, expected, tags, len] of [
  [0, "some:ok:ok:7", "0:0:0", 0],
  [1, "some:ok:err:ab", "0:0:1", 2],
  [2, "some:err:ok:9", "0:1:0", 0],
  [3, "some:err:err:cd", "0:1:1", 2],
  [4, "none", "1:0:0", 0],
]) {
  d452EchoCheck(
    `optres2mixedres_make${which}`,
    "wasm_optres2mixedres_make",
    [which],
    5,
    d452ShowOptRes2MixedRes,
    expected,
    d452OptRes2MixedTags,
    tags,
    4,
    len,
  );
}
d452EchoCheck(
  "optres2mixedres_wrap_ok_ok",
  "wasm_optres2mixedres_wrap",
  [0, 0, 0, 5, 9],
  5,
  d452ShowOptRes2MixedRes,
  "some:err:ok:6",
  d452OptRes2MixedTags,
  "0:1:0",
  4,
  0,
);
const dWrapX = allocString("x");
d452EchoCheck(
  "optres2mixedres_wrap_ok_err",
  "wasm_optres2mixedres_wrap",
  [0, 0, 1, dWrapX.ptr, dWrapX.len],
  5,
  d452ShowOptRes2MixedRes,
  "some:err:err:<x>",
  d452OptRes2MixedTags,
  "0:1:1",
  4,
  3,
);
d452EchoCheck(
  "optres2mixedres_wrap_err_ok",
  "wasm_optres2mixedres_wrap",
  [0, 1, 0, 5, 9],
  5,
  d452ShowOptRes2MixedRes,
  "some:ok:ok:7",
  d452OptRes2MixedTags,
  "0:0:0",
  4,
  0,
);
const dWrapY = allocString("y");
d452EchoCheck(
  "optres2mixedres_wrap_err_err",
  "wasm_optres2mixedres_wrap",
  [0, 1, 1, dWrapY.ptr, dWrapY.len],
  5,
  d452ShowOptRes2MixedRes,
  "some:ok:err:y?",
  d452OptRes2MixedTags,
  "0:0:1",
  4,
  2,
);
d452EchoCheck(
  "optres2mixedres_wrap_none",
  "wasm_optres2mixedres_wrap",
  [1, 0, 0, 0, 0],
  5,
  d452ShowOptRes2MixedRes,
  "none",
  d452OptRes2MixedTags,
  "1:0:0",
  4,
  0,
);
const dRowsOops = allocString("oops");
const dRowsZ = allocString("z");
d452RowsEchoCheck(
  "optres2mixedres_rows_echo",
  "wasm_optres2mixedres_rows_echo",
  [
    [0, 0, 0, 3, 0],
    [0, 0, 1, dRowsOops.ptr, dRowsOops.len],
    [0, 1, 0, 4, 0],
    [0, 1, 1, dRowsZ.ptr, dRowsZ.len],
    [3, 0, 0, 0, 0],
  ],
  5,
  d452ShowOptRes2MixedRes,
  "some:ok:ok:3;some:ok:err:oops;some:err:ok:4;some:err:err:z;none",
  d452OptRes2MixedTags,
  "0:0:0;0:0:1;0:1:0;0:1:1;1:0:0",
  [1, 3],
  3,
);
for (const [which, expected, tags, active] of [
  [
    0,
    "some:ok:ok:3;some:ok:err:ef;some:err:ok:4;some:err:err:gh;none",
    "0:0:0;0:0:1;0:1:0;0:1:1;1:0:0",
    [1, 3],
  ],
  [1, "", "", []],
  [2, "none", "1:0:0", []],
]) {
  d452RowsMakeCheck(
    `optres2mixedres_rows_make${which}`,
    "wasm_optres2mixedres_rows_make",
    which,
    5,
    d452ShowOptRes2MixedRes,
    expected,
    d452OptRes2MixedTags,
    tags,
    active,
    3,
  );
}

// D453: Option[Result[Option[Option[Str]], Str]] (6 words): outer opt,
// result tag, nested option side (two option tags, ptr, len) for Ok, or
// padded Str words for Err.
function d453ShowW6A(w) {
  if (w[0] !== 0) return "none";
  if (w[1] === 0) {
    if (w[2] !== 0) return "ok:none";
    if (w[3] !== 0) return "ok:some:none";
    return `ok:some:some:${d452ReadStr(w, 4)}`;
  }
  return `err:${d452ReadStr(w, 2)}`;
}
d453ShowW6A.freeWord = (w) => {
  if (w[0] !== 0) return -1;
  if (w[1] === 0) return w[2] === 0 && w[3] === 0 ? 4 : -1;
  return 2;
};
const d453W6ATags = (w) =>
  w[0] === 0 && w[1] === 1 ? `${w[0]}:${w[1]}` : `${w[0]}:${w[1]}:${w[2]}:${w[3]}`;
const d453AOk = allocString("hi");
d452EchoCheck(
  "d453_a_echo_ok_some",
  "wasm_d453_a_echo",
  [0, 0, 0, 0, d453AOk.ptr, d453AOk.len],
  6,
  d453ShowW6A,
  "ok:some:some:hi",
  d453W6ATags,
  "0:0:0:0",
  5,
  2,
);
const d453AErr = allocString("bad");
d452EchoCheck(
  "d453_a_echo_err",
  "wasm_d453_a_echo",
  [0, 1, d453AErr.ptr, d453AErr.len, 0, 0],
  6,
  d453ShowW6A,
  "err:bad",
  d453W6ATags,
  "0:1",
  3,
  3,
);
d452EchoCheck(
  "d453_a_echo_ok_none",
  "wasm_d453_a_echo",
  [0, 0, 1, 0, 0, 0],
  6,
  d453ShowW6A,
  "ok:none",
  d453W6ATags,
  "0:0:1:0",
  5,
  0,
);
d452EchoCheck(
  "d453_a_echo_none",
  "wasm_d453_a_echo",
  [1, 0, 0, 0, 0, 0],
  6,
  d453ShowW6A,
  "none",
  d453W6ATags,
  "1:0:0:0",
  5,
  0,
);
d452EchoCheck(
  "d453_a_make0",
  "wasm_d453_a_make",
  [0],
  6,
  d453ShowW6A,
  "ok:some:some:aaa",
  d453W6ATags,
  "0:0:0:0",
  5,
  3,
);
d452EchoCheck(
  "d453_a_make1",
  "wasm_d453_a_make",
  [1],
  6,
  d453ShowW6A,
  "err:er",
  d453W6ATags,
  "0:1",
  3,
  2,
);
d452EchoCheck(
  "d453_a_make2",
  "wasm_d453_a_make",
  [2],
  6,
  d453ShowW6A,
  "ok:none",
  d453W6ATags,
  "0:0:1:0",
  5,
  0,
);
d452EchoCheck(
  "d453_a_make3",
  "wasm_d453_a_make",
  [3],
  6,
  d453ShowW6A,
  "none",
  d453W6ATags,
  "1:0:0:0",
  5,
  0,
);
const d453ARowsX = allocString("xy");
d452RowsEchoCheck(
  "d453_a_rows_echo_ok",
  "wasm_d453_a_rows_echo",
  [
    [0, 0, 0, 0, d453ARowsX.ptr, d453ARowsX.len],
    [0, 0, 1, 0, 0, 0],
    [1, 0, 0, 0, 0, 0],
  ],
  6,
  d453ShowW6A,
  "ok:some:some:xy;ok:none;none",
  d453W6ATags,
  "0:0:0:0;0:0:1:0;1:0:0:0",
  [0],
  4,
);
const d453ARowsZ = allocString("zw");
d452RowsEchoCheck(
  "d453_a_rows_echo_err",
  "wasm_d453_a_rows_echo",
  [[0, 1, d453ARowsZ.ptr, d453ARowsZ.len, 0, 0]],
  6,
  d453ShowW6A,
  "err:zw",
  d453W6ATags,
  "0:1",
  [0],
  2,
);
// D453: Result[Option[Option[Str]], Option[Option[Str]]] (5 words): result
// tag then nested option side (two option tags, ptr, len).
function d453ShowW5B(w) {
  const side = w[1] !== 0 ? "none" : (w[2] !== 0 ? "some:none" : `some:some:${d452ReadStr(w, 3)}`);
  return `${w[0] === 0 ? "ok" : "err"}:${side}`;
}
const d453W5BTags = (w) => `${w[0]}:${w[1]}:${w[2]}`;
const d453BOk = allocString("bb");
d452EchoCheck(
  "d453_b_echo_ok_some",
  "wasm_d453_b_echo",
  [0, 0, 0, d453BOk.ptr, d453BOk.len],
  5,
  d453ShowW5B,
  "ok:some:some:bb",
  d453W5BTags,
  "0:0:0",
  4,
  2,
);
const d453BErr = allocString("cc");
d452EchoCheck(
  "d453_b_echo_err_some",
  "wasm_d453_b_echo",
  [1, 0, 0, d453BErr.ptr, d453BErr.len],
  5,
  d453ShowW5B,
  "err:some:some:cc",
  d453W5BTags,
  "1:0:0",
  4,
  2,
);
d452EchoCheck(
  "d453_b_echo_ok_none",
  "wasm_d453_b_echo",
  [0, 1, 0, 0, 0],
  5,
  d453ShowW5B,
  "ok:none",
  d453W5BTags,
  "0:1:0",
  4,
  0,
);
d452EchoCheck(
  "d453_b_echo_err_some_none",
  "wasm_d453_b_echo",
  [1, 0, 1, 0, 0],
  5,
  d453ShowW5B,
  "err:some:none",
  d453W5BTags,
  "1:0:1",
  4,
  0,
);
// D453: Option[Option[Result[Option[Option[Option[Str]]], Int]]] (8 words):
// two outer option tags, result tag, depth-three string option side (three
// option tags, ptr, len) for Ok, or value plus padding for Err.
function d453ShowW8C(w) {
  if (w[0] !== 0) return "none";
  if (w[1] !== 0) return "some:none";
  if (w[2] === 1) return `err:${w[3]}`;
  if (w[3] !== 0) return "ok:none";
  if (w[4] !== 0) return "ok:some:none";
  if (w[5] !== 0) return "ok:some:some:none";
  return `ok:some:some:some:${d452ReadStr(w, 6)}`;
}
d453ShowW8C.freeWord = (w) =>
  w[0] === 0 && w[1] === 0 && w[2] === 0 && w[3] === 0 && w[4] === 0 && w[5] === 0 ? 6 : -1;
const d453W8CTags = (w) => `${w[0]}:${w[1]}:${w[2]}:${w[3]}:${w[4]}:${w[5]}`;
const d453CSome = allocString("cccc");
d452EchoCheck(
  "d453_c_echo_ok_some_some_some",
  "wasm_d453_c_echo",
  [0, 0, 0, 0, 0, 0, d453CSome.ptr, d453CSome.len],
  8,
  d453ShowW8C,
  "ok:some:some:some:cccc",
  d453W8CTags,
  "0:0:0:0:0:0",
  7,
  4,
);
d452EchoCheck(
  "d453_c_echo_ok_none",
  "wasm_d453_c_echo",
  [0, 0, 0, 1, 0, 0, 0, 0],
  8,
  d453ShowW8C,
  "ok:none",
  d453W8CTags,
  "0:0:0:1:0:0",
  7,
  0,
);
d452EchoCheck(
  "d453_c_echo_ok_some_none",
  "wasm_d453_c_echo",
  [0, 0, 0, 0, 1, 0, 0, 0],
  8,
  d453ShowW8C,
  "ok:some:none",
  d453W8CTags,
  "0:0:0:0:1:0",
  7,
  0,
);
d452EchoCheck(
  "d453_c_echo_ok_some_some_none",
  "wasm_d453_c_echo",
  [0, 0, 0, 0, 0, 1, 0, 0],
  8,
  d453ShowW8C,
  "ok:some:some:none",
  d453W8CTags,
  "0:0:0:0:0:1",
  7,
  0,
);
d452EchoCheck(
  "d453_c_echo_err",
  "wasm_d453_c_echo",
  [0, 0, 1, 9, 0, 0, 0, 0],
  8,
  d453ShowW8C,
  "err:9",
  d453W8CTags,
  "0:0:1:9:0:0",
  7,
  0,
);
d452EchoCheck(
  "d453_c_echo_some_none",
  "wasm_d453_c_echo",
  [0, 1, 0, 0, 0, 0, 0, 0],
  8,
  d453ShowW8C,
  "some:none",
  d453W8CTags,
  "0:1:0:0:0:0",
  7,
  0,
);
d452EchoCheck(
  "d453_c_echo_none",
  "wasm_d453_c_echo",
  [1, 0, 0, 0, 0, 0, 0, 0],
  8,
  d453ShowW8C,
  "none",
  d453W8CTags,
  "1:0:0:0:0:0",
  7,
  0,
);
// D455: Option[List[T]] composite sides inside nested enum-shaped rows.
function d455ReadInts(ptr, len) {
  const base = Number(ptr);
  return Array.from({ length: Number(len) }, (_, index) =>
    Number(dv().getBigInt64(base + index * 8, true)),
  );
}
function d455AllocInts(values) {
  const ptr = e.octo_alloc(BigInt(values.length * 8));
  values.forEach((value, index) => {
    dv().setBigInt64(Number(ptr) + index * 8, BigInt(value), true);
  });
  return { ptr: Number(ptr), len: values.length };
}
function d455Decode(ptr, len) {
  const n = Number(len);
  if (n === 0) return "";
  return decoder.decode(new Uint8Array(e.memory.buffer, Number(ptr), n));
}
function d455ReadStrList(ptr, len) {
  const out = [];
  for (let index = 0; index < Number(len); index += 1) {
    const base = Number(ptr) + index * 16;
    const sp = dv().getInt32(base, true);
    const sl = Number(dv().getBigInt64(base + 8, true));
    out.push(d455Decode(sp, sl));
  }
  return out;
}
function d455FreeStrList(ptr, len) {
  for (let index = 0; index < Number(len); index += 1) {
    const sp = dv().getInt32(Number(ptr) + index * 16, true);
    freeActive(sp);
  }
  freeActive(Number(ptr));
}
function d455ReadRowsFromList(list, words) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * words * 8;
    rows.push(
      Array.from({ length: words }, (_, word) =>
        Number(dv().getBigInt64(base + word * 8, true)),
      ),
    );
  }
  return rows;
}
function d455EchoCheck(label, name, input, words, show, tagOf, expectedShow, expectedTags, freeRow) {
  const out = e.octo_alloc(BigInt(words * 8));
  e[name](out, ...input.map((value) => BigInt(value)));
  const row = readCWordsRow(out, words);
  const tags = tagOf(row);
  const rendered = show(row);
  check(tags === expectedTags && rendered === expectedShow, `${label} ${tags}|${rendered}`);
  console.log(`wasm_${label}=${tags}|${rendered}`);
  freeRow(row);
  e.octo_free(out);
}
function d455MakeCheck(label, name, which, words, show, tagOf, expectedShow, expectedTags, freeRow) {
  const out = e.octo_alloc(BigInt(words * 8));
  e[name](out, BigInt(which));
  const row = readCWordsRow(out, words);
  const tags = tagOf(row);
  const rendered = show(row);
  check(tags === expectedTags && rendered === expectedShow, `${label} ${tags}|${rendered}`);
  console.log(`wasm_${label}=${tags}|${rendered}`);
  freeRow(row);
  e.octo_free(out);
}
function d455RowsEchoCheck(label, name, inputRows, words, show, tagOf, expectedShow, expectedTags, freeRow) {
  const out = e.octo_alloc(16n);
  const ptr = d452AllocFixedRows(inputRows, words);
  e[name](out, ptr, BigInt(inputRows.length));
  const list = readCList(out);
  const rows = d455ReadRowsFromList(list, words);
  const tags = rows.map(tagOf).join(";");
  const text = rows.map(show).join(";");
  check(tags === expectedTags && text === expectedShow, `${label} ${tags}|${text}`);
  console.log(`wasm_${label}=${tags}|${text}`);
  for (const row of rows) freeRow(row);
  freeActive(list.ptr);
  e.octo_free(out);
}
function d455RowsMakeCheck(label, name, words, show, tagOf, expectedShow, expectedTags, freeRow) {
  const out = e.octo_alloc(16n);
  e[name](out);
  const list = readCList(out);
  const rows = d455ReadRowsFromList(list, words);
  const tags = rows.map(tagOf).join(";");
  const text = rows.map(show).join(";");
  check(tags === expectedTags && text === expectedShow, `${label} ${tags}|${text}`);
  console.log(`wasm_${label}=${tags}|${text}`);
  for (const row of rows) freeRow(row);
  freeActive(list.ptr);
  e.octo_free(out);
}
const d455ATag = (w) => (w[0] === 0 ? `0:${w[1]}` : "1");
function d455ShowA(w) {
  if (w[0] === 0) {
    if (w[1] === 0) return `ok:some:[${d455ReadInts(w[2], w[3]).join(",")}]`;
    if (w[1] === 1) return "ok:none";
    return `ok:rawopt:${w[1]}`;
  }
  if (w[0] === 1) return `err:${d455Decode(w[1], w[2])}`;
  return `rawres:${w[0]}`;
}
function d455FreeA(w) {
  if (w[0] === 0 && w[1] === 0) freeActive(w[2]);
  if (w[0] === 1) freeActive(w[1]);
}
const d455BTag = (w) => `${w[0]}:${w[1]}`;
function d455ShowB(w) {
  if (w[0] === 0) {
    if (w[1] === 0) return `ok:some:${d455Decode(w[2], w[3])}`;
    if (w[1] === 1) return "ok:none";
    return `ok:rawopt:${w[1]}`;
  }
  if (w[0] === 1) {
    if (w[1] === 0) return `err:some:[${d455ReadInts(w[2], w[3]).join(",")}]`;
    if (w[1] === 1) return "err:none";
    return `err:rawopt:${w[1]}`;
  }
  return `rawres:${w[0]}`;
}
function d455FreeB(w) {
  if (w[1] === 0) freeActive(w[2]);
}
const d455CTag = (w) => {
  if (w[0] !== 0) return "1";
  return w[1] === 0 ? `0:0:${w[2]}` : "0:1";
};
function d455ShowC(w) {
  if (w[0] !== 0) return w[0] === 1 ? "none" : `rawopt:${w[0]}`;
  if (w[1] === 0) {
    if (w[2] === 0) return `some:ok:some:[${d455ReadInts(w[3], w[4]).join(",")}]`;
    if (w[2] === 1) return "some:ok:none";
    return `some:ok:rawopt:${w[2]}`;
  }
  if (w[1] === 1) return `some:err:${d455Decode(w[2], w[3])}`;
  return `some:rawres:${w[1]}`;
}
function d455FreeC(w) {
  if (w[0] === 0 && w[1] === 0 && w[2] === 0) freeActive(w[3]);
  if (w[0] === 0 && w[1] === 1) freeActive(w[2]);
}
const d455DTag = (w) => {
  if (w[0] !== 0) return "1";
  if (w[1] === 0) return `0:0:${w[2]}:${w[3]}`;
  return `0:1:${w[2]}`;
};
function d455ShowD(w) {
  if (w[0] !== 0) return w[0] === 1 ? "none" : `rawopt:${w[0]}`;
  if (w[1] === 0) {
    if (w[2] === 0 && w[3] === 0) return `some:ok:some:some:${d455Decode(w[4], w[5])}`;
    if (w[2] === 0 && w[3] === 1) return "some:ok:some:none";
    if (w[2] === 1) return "some:ok:none";
    return `some:ok:raw:${w[2]}:${w[3]}`;
  }
  if (w[1] === 1) {
    if (w[2] === 0) return `some:err:some:[${d455ReadInts(w[3], w[4]).join(",")}]`;
    if (w[2] === 1) return "some:err:none";
    return `some:err:rawopt:${w[2]}`;
  }
  return `some:rawres:${w[1]}`;
}
function d455FreeD(w) {
  if (w[0] === 0 && w[1] === 0 && w[2] === 0 && w[3] === 0) freeActive(w[4]);
  if (w[0] === 0 && w[1] === 1 && w[2] === 0) freeActive(w[3]);
}
const d455ETag = (w) => `${w[0]}:${w[1]}`;
function d455ShowE(w) {
  if (w[0] === 0) {
    if (w[1] === 0) return "ok:dot";
    if (w[1] === 1) return `ok:circle:${w[2]}`;
    if (w[1] === 2) return w[2] === 0 ? "ok:flag:false" : "ok:flag:true";
    return `ok:raw:${w[1]}`;
  }
  if (w[0] === 1) {
    if (w[1] === 0) return `err:some:[${d455ReadInts(w[2], w[3]).join(",")}]`;
    if (w[1] === 1) return "err:none";
    return `err:rawopt:${w[1]}`;
  }
  return `rawres:${w[0]}`;
}
function d455FreeE(w) {
  if (w[0] === 1 && w[1] === 0) freeActive(w[2]);
}
const d455HTag = (w) => `${w[0]}:${w[1]}`;
function d455ShowH(w) {
  if (w[0] !== 0) return w[0] === 1 ? "none" : `rawopt:${w[0]}`;
  if (w[1] === 0) return `some:some:[${d455ReadInts(w[2], w[3]).join(",")}]`;
  if (w[1] === 1) return "some:none";
  return `some:rawopt:${w[1]}`;
}
function d455FreeH(w) {
  if (w[0] === 0 && w[1] === 0) freeActive(w[2]);
}
const d455JTag = (w) => `${w[0]}:${w[1]}`;
function d455ShowJ(w) {
  const strs = () => d455ReadStrList(w[2], w[3]).map((text) => `"${text}"`).join(",");
  if (w[0] === 0) {
    if (w[1] === 0) return `ok:some:[${strs()}]`;
    if (w[1] === 1) return "ok:none";
    return `ok:rawopt:${w[1]}`;
  }
  if (w[0] === 1) {
    if (w[1] === 0) return `err:some:[${strs()}]`;
    if (w[1] === 1) return "err:none";
    return `err:rawopt:${w[1]}`;
  }
  return `rawres:${w[0]}`;
}
function d455FreeJ(w) {
  if (w[1] === 0) d455FreeStrList(w[2], w[3]);
}

const d455AInts = d455AllocInts([1, 2, 3]);
d455EchoCheck(
  "d455_a_echo_ok_some",
  "wasm_d455_a_echo",
  [0, 0, d455AInts.ptr, d455AInts.len],
  4,
  d455ShowA,
  d455ATag,
  "ok:some:[1,2,3]",
  "0:0",
  d455FreeA,
);
const d455AStr = allocString("abc");
d455EchoCheck(
  "d455_a_echo_err",
  "wasm_d455_a_echo",
  [1, d455AStr.ptr, d455AStr.len, 0],
  4,
  d455ShowA,
  d455ATag,
  "err:abc",
  "1",
  d455FreeA,
);
d455EchoCheck(
  "d455_a_echo_ok_none",
  "wasm_d455_a_echo",
  [0, 1, 0, 0],
  4,
  d455ShowA,
  d455ATag,
  "ok:none",
  "0:1",
  d455FreeA,
);
for (const [which, expectedShow, expectedTags] of [
  [0, "ok:some:[1,2,3]", "0:0"],
  [1, "err:abc", "1"],
  [2, "ok:none", "0:1"],
]) {
  d455MakeCheck(
    `d455_a_make${which}`,
    "wasm_d455_a_make",
    which,
    4,
    d455ShowA,
    d455ATag,
    expectedShow,
    expectedTags,
    d455FreeA,
  );
}

const d455BStr = allocString("hi!");
d455EchoCheck(
  "d455_b_echo_ok_some",
  "wasm_d455_b_echo",
  [0, 0, d455BStr.ptr, d455BStr.len],
  4,
  d455ShowB,
  d455BTag,
  "ok:some:hi!",
  "0:0",
  d455FreeB,
);
d455EchoCheck(
  "d455_b_echo_ok_none",
  "wasm_d455_b_echo",
  [0, 1, 0, 0],
  4,
  d455ShowB,
  d455BTag,
  "ok:none",
  "0:1",
  d455FreeB,
);
const d455BInts = d455AllocInts([7, 8]);
d455EchoCheck(
  "d455_b_echo_err_some",
  "wasm_d455_b_echo",
  [1, 0, d455BInts.ptr, d455BInts.len],
  4,
  d455ShowB,
  d455BTag,
  "err:some:[7,8]",
  "1:0",
  d455FreeB,
);
d455EchoCheck(
  "d455_b_echo_err_none",
  "wasm_d455_b_echo",
  [1, 1, 0, 0],
  4,
  d455ShowB,
  d455BTag,
  "err:none",
  "1:1",
  d455FreeB,
);
for (const [which, expectedShow, expectedTags] of [
  [0, "ok:some:hi!", "0:0"],
  [1, "err:some:[7,8]", "1:0"],
  [2, "err:none", "1:1"],
  [3, "ok:none", "0:1"],
]) {
  d455MakeCheck(
    `d455_b_make${which}`,
    "wasm_d455_b_make",
    which,
    4,
    d455ShowB,
    d455BTag,
    expectedShow,
    expectedTags,
    d455FreeB,
  );
}

const d455CInts = d455AllocInts([3, 4]);
d455EchoCheck(
  "d455_c_echo_ok_some",
  "wasm_d455_c_echo",
  [0, 0, 0, d455CInts.ptr, d455CInts.len],
  5,
  d455ShowC,
  d455CTag,
  "some:ok:some:[3,4]",
  "0:0:0",
  d455FreeC,
);
const d455CStr = allocString("zz");
d455EchoCheck(
  "d455_c_echo_err",
  "wasm_d455_c_echo",
  [0, 1, d455CStr.ptr, d455CStr.len, 0],
  5,
  d455ShowC,
  d455CTag,
  "some:err:zz",
  "0:1",
  d455FreeC,
);
d455EchoCheck(
  "d455_c_echo_ok_none",
  "wasm_d455_c_echo",
  [0, 0, 1, 0, 0],
  5,
  d455ShowC,
  d455CTag,
  "some:ok:none",
  "0:0:1",
  d455FreeC,
);
d455EchoCheck(
  "d455_c_echo_none",
  "wasm_d455_c_echo",
  [1, 0, 0, 0, 0],
  5,
  d455ShowC,
  d455CTag,
  "none",
  "1",
  d455FreeC,
);
for (const [which, expectedShow, expectedTags] of [
  [0, "some:ok:some:[3,4]", "0:0:0"],
  [1, "some:err:zz", "0:1"],
  [2, "none", "1"],
  [3, "some:ok:none", "0:0:1"],
]) {
  d455MakeCheck(
    `d455_c_make${which}`,
    "wasm_d455_c_make",
    which,
    5,
    d455ShowC,
    d455CTag,
    expectedShow,
    expectedTags,
    d455FreeC,
  );
}

const d455DStr = allocString("qq");
d455EchoCheck(
  "d455_d_echo_ok_some_some",
  "wasm_d455_d_echo",
  [0, 0, 0, 0, d455DStr.ptr, d455DStr.len],
  6,
  d455ShowD,
  d455DTag,
  "some:ok:some:some:qq",
  "0:0:0:0",
  d455FreeD,
);
d455EchoCheck(
  "d455_d_echo_ok_some_none",
  "wasm_d455_d_echo",
  [0, 0, 0, 1, 0, 0],
  6,
  d455ShowD,
  d455DTag,
  "some:ok:some:none",
  "0:0:0:1",
  d455FreeD,
);
d455EchoCheck(
  "d455_d_echo_ok_none",
  "wasm_d455_d_echo",
  [0, 0, 1, 0, 0, 0],
  6,
  d455ShowD,
  d455DTag,
  "some:ok:none",
  "0:0:1:0",
  d455FreeD,
);
const d455DInts = d455AllocInts([9, 1, 2]);
d455EchoCheck(
  "d455_d_echo_err_some",
  "wasm_d455_d_echo",
  [0, 1, 0, d455DInts.ptr, d455DInts.len, 0],
  6,
  d455ShowD,
  d455DTag,
  "some:err:some:[9,1,2]",
  "0:1:0",
  d455FreeD,
);
d455EchoCheck(
  "d455_d_echo_err_none",
  "wasm_d455_d_echo",
  [0, 1, 1, 0, 0, 0],
  6,
  d455ShowD,
  d455DTag,
  "some:err:none",
  "0:1:1",
  d455FreeD,
);
d455EchoCheck(
  "d455_d_echo_none",
  "wasm_d455_d_echo",
  [1, 0, 0, 0, 0, 0],
  6,
  d455ShowD,
  d455DTag,
  "none",
  "1",
  d455FreeD,
);
for (const [which, expectedShow, expectedTags] of [
  [0, "some:ok:some:some:qq", "0:0:0:0"],
  [1, "some:err:some:[9,1,2]", "0:1:0"],
  [2, "none", "1"],
  [3, "some:ok:some:none", "0:0:0:1"],
]) {
  d455MakeCheck(
    `d455_d_make${which}`,
    "wasm_d455_d_make",
    which,
    6,
    d455ShowD,
    d455DTag,
    expectedShow,
    expectedTags,
    d455FreeD,
  );
}

d455EchoCheck(
  "d455_e_echo_dot",
  "wasm_d455_e_echo",
  [0, 0, 0, 0],
  4,
  d455ShowE,
  d455ETag,
  "ok:dot",
  "0:0",
  d455FreeE,
);
d455EchoCheck(
  "d455_e_echo_circle",
  "wasm_d455_e_echo",
  [0, 1, 5, 0],
  4,
  d455ShowE,
  d455ETag,
  "ok:circle:5",
  "0:1",
  d455FreeE,
);
const d455EInts = d455AllocInts([6]);
d455EchoCheck(
  "d455_e_echo_err_some",
  "wasm_d455_e_echo",
  [1, 0, d455EInts.ptr, d455EInts.len],
  4,
  d455ShowE,
  d455ETag,
  "err:some:[6]",
  "1:0",
  d455FreeE,
);
d455EchoCheck(
  "d455_e_echo_err_none",
  "wasm_d455_e_echo",
  [1, 1, 0, 0],
  4,
  d455ShowE,
  d455ETag,
  "err:none",
  "1:1",
  d455FreeE,
);
for (const [which, expectedShow, expectedTags] of [
  [0, "ok:dot", "0:0"],
  [1, "ok:circle:5", "0:1"],
  [2, "err:some:[6]", "1:0"],
  [3, "err:none", "1:1"],
]) {
  d455MakeCheck(
    `d455_e_make${which}`,
    "wasm_d455_e_make",
    which,
    4,
    d455ShowE,
    d455ETag,
    expectedShow,
    expectedTags,
    d455FreeE,
  );
}

const d455HInts = d455AllocInts([2, 3]);
d455EchoCheck(
  "d455_h_echo_some_some",
  "wasm_d455_h_echo",
  [0, 0, d455HInts.ptr, d455HInts.len],
  4,
  d455ShowH,
  d455HTag,
  "some:some:[2,3]",
  "0:0",
  d455FreeH,
);
d455EchoCheck(
  "d455_h_echo_some_none",
  "wasm_d455_h_echo",
  [0, 1, 0, 0],
  4,
  d455ShowH,
  d455HTag,
  "some:none",
  "0:1",
  d455FreeH,
);
d455EchoCheck(
  "d455_h_echo_none",
  "wasm_d455_h_echo",
  [1, 0, 0, 0],
  4,
  d455ShowH,
  d455HTag,
  "none",
  "1:0",
  d455FreeH,
);
for (const [which, expectedShow, expectedTags] of [
  [0, "some:some:[2,3]", "0:0"],
  [1, "some:none", "0:1"],
  [2, "none", "1:0"],
]) {
  d455MakeCheck(
    `d455_h_make${which}`,
    "wasm_d455_h_make",
    which,
    4,
    d455ShowH,
    d455HTag,
    expectedShow,
    expectedTags,
    d455FreeH,
  );
}

const d455JList = allocStrList(["ab", "cde"]);
d455EchoCheck(
  "d455_j_echo_ok_some",
  "wasm_d455_j_echo",
  [0, 0, d455JList.ptr, d455JList.len],
  4,
  d455ShowJ,
  d455JTag,
  'ok:some:["ab","cde"]',
  "0:0",
  d455FreeJ,
);
const d455JErrList = allocStrList(["xyz"]);
d455EchoCheck(
  "d455_j_echo_err_some",
  "wasm_d455_j_echo",
  [1, 0, d455JErrList.ptr, d455JErrList.len],
  4,
  d455ShowJ,
  d455JTag,
  'err:some:["xyz"]',
  "1:0",
  d455FreeJ,
);
d455EchoCheck(
  "d455_j_echo_ok_none",
  "wasm_d455_j_echo",
  [0, 1, 0, 0],
  4,
  d455ShowJ,
  d455JTag,
  "ok:none",
  "0:1",
  d455FreeJ,
);
d455EchoCheck(
  "d455_j_echo_err_none",
  "wasm_d455_j_echo",
  [1, 1, 0, 0],
  4,
  d455ShowJ,
  d455JTag,
  "err:none",
  "1:1",
  d455FreeJ,
);
for (const [which, expectedShow, expectedTags] of [
  [0, 'ok:some:["ab","cde"]', "0:0"],
  [1, 'err:some:["xyz"]', "1:0"],
  [2, "ok:none", "0:1"],
]) {
  d455MakeCheck(
    `d455_j_make${which}`,
    "wasm_d455_j_make",
    which,
    4,
    d455ShowJ,
    d455JTag,
    expectedShow,
    expectedTags,
    d455FreeJ,
  );
}

const d455FStr = allocString("abc");
const d455FInts = d455AllocInts([5, 6]);
d455RowsEchoCheck(
  "d455_f_rows_echo",
  "wasm_d455_f_echo",
  [
    [0, 0, d455FStr.ptr, d455FStr.len],
    [1, 0, d455FInts.ptr, d455FInts.len],
    [0, 1, 0, 0],
    [1, 1, 0, 0],
  ],
  4,
  d455ShowB,
  d455BTag,
  "ok:some:abc;err:some:[5,6];ok:none;err:none",
  "0:0;1:0;0:1;1:1",
  d455FreeB,
);
d455RowsMakeCheck(
  "d455_f_rows_make",
  "wasm_d455_f_make",
  4,
  d455ShowB,
  d455BTag,
  "ok:some:abc;err:some:[5,6];ok:none;err:none",
  "0:0;1:0;0:1;1:1",
  d455FreeB,
);
const d455GInts = d455AllocInts([7, 8]);
const d455GStr = allocString("qrs");
d455RowsEchoCheck(
  "d455_g_rows_echo",
  "wasm_d455_g_echo",
  [
    [0, 0, d455GInts.ptr, d455GInts.len],
    [1, d455GStr.ptr, d455GStr.len, 0],
    [0, 1, 0, 0],
  ],
  4,
  d455ShowA,
  d455ATag,
  "ok:some:[7,8];err:qrs;ok:none",
  "0:0;1;0:1",
  d455FreeA,
);
d455RowsMakeCheck(
  "d455_g_rows_make",
  "wasm_d455_g_make",
  4,
  d455ShowA,
  d455ATag,
  "ok:some:[7,8];err:qrs;ok:none",
  "0:0;1;0:1",
  d455FreeA,
);
function d456ShowA(w) {
  if (w[0] === 0) return `ok:[${d455ReadInts(w[1], w[2]).join(",")}]`;
  if (w[0] === 1) return `err:${d455Decode(w[1], w[2])}`;
  return `rawres:${w[0]}`;
}
function d456FreeA(w) {
  if (w[0] === 0 || w[0] === 1) freeActive(w[1]);
}
const d456ATag = (w) => (w[0] === 0 ? "0" : w[0] === 1 ? "1" : `raw:${w[0]}`);
function d456ShowB(w) {
  if (w[0] === 0) {
    const strs = d455ReadStrList(w[1], w[2])
      .map((text) => `"${text}"`)
      .join(",");
    return `ok:[${strs}]`;
  }
  if (w[0] === 1) return `err:[${d455ReadInts(w[1], w[2]).join(",")}]`;
  return `rawres:${w[0]}`;
}
function d456FreeB(w) {
  if (w[0] === 0) d455FreeStrList(w[1], w[2]);
  else if (w[0] === 1) freeActive(w[1]);
}
const d456BTag = (w) => (w[0] === 0 ? "0" : w[0] === 1 ? "1" : `raw:${w[0]}`);
function d456CTag(w) {
  if (w[0] !== 0) return w[0] === 1 ? "1" : `raw:${w[0]}`;
  if (w[1] === 0) return "0:0";
  if (w[1] === 1) return "0:1";
  return `0:raw:${w[1]}`;
}
function d456ShowC(w) {
  if (w[0] !== 0) return w[0] === 1 ? "none" : `rawopt:${w[0]}`;
  if (w[1] === 0) return `some:ok:[${d455ReadInts(w[2], w[3]).join(",")}]`;
  if (w[1] === 1) return `some:err:${d455Decode(w[2], w[3])}`;
  return `some:rawres:${w[1]}`;
}
function d456FreeC(w) {
  if (w[0] === 0 && (w[1] === 0 || w[1] === 1)) freeActive(w[2]);
}
function d456DTag(w) {
  if (w[0] !== 0) return w[0] === 1 ? "1" : `raw:${w[0]}`;
  if (w[1] === 0) return "0:0";
  if (w[1] === 1) return "0:1";
  return `0:raw:${w[1]}`;
}
function d456ShowD(w) {
  if (w[0] === 0) {
    if (w[1] === 0) return `ok:some:${d455Decode(w[2], w[3])}`;
    if (w[1] === 1) return "ok:none";
    return `ok:rawopt:${w[1]}`;
  }
  if (w[0] === 1) return `err:[${d455ReadInts(w[1], w[2]).join(",")}]`;
  return `rawres:${w[0]}`;
}
function d456FreeD(w) {
  if (w[0] === 0 && w[1] === 0) freeActive(w[2]);
  if (w[0] === 1) freeActive(w[1]);
}
function d456ETag(w) {
  if (w[0] !== 0) return w[0] === 1 ? "1" : `raw:${w[0]}`;
  if (w[1] === 0) return "0:0";
  if (w[1] === 1) {
    if (w[2] === 0) return "0:1:0";
    if (w[2] === 1) return "0:1:1";
    return `0:1:raw:${w[2]}`;
  }
  return `0:raw:${w[1]}`;
}
function d456ShowE(w) {
  if (w[0] !== 0) return w[0] === 1 ? "none" : `rawopt:${w[0]}`;
  if (w[1] === 0) {
    const strs = d455ReadStrList(w[2], w[3])
      .map((text) => `"${text}"`)
      .join(",");
    return `some:ok:[${strs}]`;
  }
  if (w[1] === 1) {
    if (w[2] === 0) return `some:err:some:[${d455ReadInts(w[3], w[4]).join(",")}]`;
    if (w[2] === 1) return "some:err:none";
    return `some:err:rawopt:${w[2]}`;
  }
  return `some:rawres:${w[1]}`;
}
function d456FreeE(w) {
  if (w[0] === 0 && w[1] === 0) d455FreeStrList(w[2], w[3]);
  if (w[0] === 0 && w[1] === 1 && w[2] === 0) freeActive(w[3]);
}

const d456AInts = d455AllocInts([1, 2, 3]);
d455EchoCheck(
  "d456_a_echo_ok",
  "wasm_d456_a_echo",
  [0, d456AInts.ptr, d456AInts.len],
  3,
  d456ShowA,
  d456ATag,
  "ok:[1,2,3]",
  "0",
  d456FreeA,
);
const d456AStr = allocString("abc");
d455EchoCheck(
  "d456_a_echo_err",
  "wasm_d456_a_echo",
  [1, d456AStr.ptr, d456AStr.len],
  3,
  d456ShowA,
  d456ATag,
  "err:abc",
  "1",
  d456FreeA,
);
for (const [which, expectedShow, expectedTags] of [
  [0, "ok:[1,2,3]", "0"],
  [1, "err:abc", "1"],
]) {
  d455MakeCheck(
    `d456_a_make${which}`,
    "wasm_d456_a_make",
    which,
    3,
    d456ShowA,
    d456ATag,
    expectedShow,
    expectedTags,
    d456FreeA,
  );
}

const d456BStrList = allocStrList(["ab", "cde"]);
d455EchoCheck(
  "d456_b_echo_ok",
  "wasm_d456_b_echo",
  [0, d456BStrList.ptr, d456BStrList.len],
  3,
  d456ShowB,
  d456BTag,
  'ok:["ab","cde"]',
  "0",
  d456FreeB,
);
const d456BInts = d455AllocInts([7, 8]);
d455EchoCheck(
  "d456_b_echo_err",
  "wasm_d456_b_echo",
  [1, d456BInts.ptr, d456BInts.len],
  3,
  d456ShowB,
  d456BTag,
  "err:[7,8]",
  "1",
  d456FreeB,
);
for (const [which, expectedShow, expectedTags] of [
  [0, 'ok:["ab","cde"]', "0"],
  [1, "err:[7,8]", "1"],
]) {
  d455MakeCheck(
    `d456_b_make${which}`,
    "wasm_d456_b_make",
    which,
    3,
    d456ShowB,
    d456BTag,
    expectedShow,
    expectedTags,
    d456FreeB,
  );
}

const d456CInts = d455AllocInts([3, 4]);
d455EchoCheck(
  "d456_c_echo_ok",
  "wasm_d456_c_echo",
  [0, 0, d456CInts.ptr, d456CInts.len],
  4,
  d456ShowC,
  d456CTag,
  "some:ok:[3,4]",
  "0:0",
  d456FreeC,
);
const d456CStr = allocString("zz");
d455EchoCheck(
  "d456_c_echo_err",
  "wasm_d456_c_echo",
  [0, 1, d456CStr.ptr, d456CStr.len],
  4,
  d456ShowC,
  d456CTag,
  "some:err:zz",
  "0:1",
  d456FreeC,
);
d455EchoCheck(
  "d456_c_echo_none",
  "wasm_d456_c_echo",
  [1, 0, 0, 0],
  4,
  d456ShowC,
  d456CTag,
  "none",
  "1",
  d456FreeC,
);
for (const [which, expectedShow, expectedTags] of [
  [0, "some:ok:[3,4]", "0:0"],
  [1, "some:err:zz", "0:1"],
  [2, "none", "1"],
]) {
  d455MakeCheck(
    `d456_c_make${which}`,
    "wasm_d456_c_make",
    which,
    4,
    d456ShowC,
    d456CTag,
    expectedShow,
    expectedTags,
    d456FreeC,
  );
}

const d456DStr = allocString("hi!");
d455EchoCheck(
  "d456_d_echo_ok_some",
  "wasm_d456_d_echo",
  [0, 0, d456DStr.ptr, d456DStr.len],
  4,
  d456ShowD,
  d456DTag,
  "ok:some:hi!",
  "0:0",
  d456FreeD,
);
d455EchoCheck(
  "d456_d_echo_ok_none",
  "wasm_d456_d_echo",
  [0, 1, 0, 0],
  4,
  d456ShowD,
  d456DTag,
  "ok:none",
  "0:1",
  d456FreeD,
);
const d456DInts = d455AllocInts([9, 1]);
d455EchoCheck(
  "d456_d_echo_err",
  "wasm_d456_d_echo",
  [1, d456DInts.ptr, d456DInts.len, 0],
  4,
  d456ShowD,
  d456DTag,
  "err:[9,1]",
  "1",
  d456FreeD,
);
for (const [which, expectedShow, expectedTags] of [
  [0, "ok:some:hi!", "0:0"],
  [1, "ok:none", "0:1"],
  [2, "err:[9,1]", "1"],
]) {
  d455MakeCheck(
    `d456_d_make${which}`,
    "wasm_d456_d_make",
    which,
    4,
    d456ShowD,
    d456DTag,
    expectedShow,
    expectedTags,
    d456FreeD,
  );
}

const d456EStrList = allocStrList(["qq"]);
d455EchoCheck(
  "d456_e_echo_ok",
  "wasm_d456_e_echo",
  [0, 0, d456EStrList.ptr, d456EStrList.len, 0],
  5,
  d456ShowE,
  d456ETag,
  'some:ok:["qq"]',
  "0:0",
  d456FreeE,
);
const d456EInts = d455AllocInts([5, 6]);
d455EchoCheck(
  "d456_e_echo_err_some",
  "wasm_d456_e_echo",
  [0, 1, 0, d456EInts.ptr, d456EInts.len],
  5,
  d456ShowE,
  d456ETag,
  "some:err:some:[5,6]",
  "0:1:0",
  d456FreeE,
);
d455EchoCheck(
  "d456_e_echo_err_none",
  "wasm_d456_e_echo",
  [0, 1, 1, 0, 0],
  5,
  d456ShowE,
  d456ETag,
  "some:err:none",
  "0:1:1",
  d456FreeE,
);
d455EchoCheck(
  "d456_e_echo_none",
  "wasm_d456_e_echo",
  [1, 0, 0, 0, 0],
  5,
  d456ShowE,
  d456ETag,
  "none",
  "1",
  d456FreeE,
);
for (const [which, expectedShow, expectedTags] of [
  [0, 'some:ok:["qq"]', "0:0"],
  [1, "some:err:some:[5,6]", "0:1:0"],
  [2, "some:err:none", "0:1:1"],
  [3, "none", "1"],
]) {
  d455MakeCheck(
    `d456_e_make${which}`,
    "wasm_d456_e_make",
    which,
    5,
    d456ShowE,
    d456ETag,
    expectedShow,
    expectedTags,
    d456FreeE,
  );
}

const d456FInts = d455AllocInts([7, 8]);
const d456FStr = allocString("qrs");
d455RowsEchoCheck(
  "d456_f_rows_echo",
  "wasm_d456_f_echo",
  [
    [0, d456FInts.ptr, d456FInts.len],
    [1, d456FStr.ptr, d456FStr.len],
  ],
  3,
  d456ShowA,
  d456ATag,
  "ok:[7,8];err:qrs",
  "0;1",
  d456FreeA,
);
d455RowsMakeCheck(
  "d456_f_rows_make",
  "wasm_d456_f_make",
  3,
  d456ShowA,
  d456ATag,
  "ok:[7,8];err:qrs",
  "0;1",
  d456FreeA,
);
const d456GStr = allocString("abc");
const d456GInts = d455AllocInts([4, 5]);
d455RowsEchoCheck(
  "d456_g_rows_echo",
  "wasm_d456_g_echo",
  [
    [0, 0, d456GStr.ptr, d456GStr.len],
    [1, d456GInts.ptr, d456GInts.len, 0],
    [0, 1, 0, 0],
  ],
  4,
  d456ShowD,
  d456DTag,
  "ok:some:abc;err:[4,5];ok:none",
  "0:0;1;0:1",
  d456FreeD,
);
d455RowsMakeCheck(
  "d456_g_rows_make",
  "wasm_d456_g_make",
  4,
  d456ShowD,
  d456DTag,
  "ok:some:abc;err:[4,5];ok:none",
  "0:0;1;0:1",
  d456FreeD,
);
const vecSum = e.wasm_vec4_sum(1n, 2n, 3n, 4n);
check(vecSum === 10n, `vec4 sum ${vecSum}`);
console.log(`wasm_vec4_sum=${vecSum}`);

const vecMakeOut = e.octo_alloc(32n);
e.wasm_vec4_make(vecMakeOut);
const vecMade = [0, 1, 2, 3].map((lane) =>
  Number(dv().getBigInt64(Number(vecMakeOut) + lane * 8, true)),
);
check(vecMade.join(",") === "1,2,3,4", `vec4 make ${vecMade}`);
console.log(`wasm_vec4_make=${vecMade.join(",")}`);
e.octo_free(vecMakeOut);

const vecBoolOut = e.octo_alloc(16n);
e.wasm_vec_b2_norm(vecBoolOut, 5n, 0n);
const vecBool = [0, 1].map((lane) =>
  Number(dv().getBigInt64(Number(vecBoolOut) + lane * 8, true)),
);
check(vecBool.join(",") === "1,0", `vec bool norm ${vecBool}`);
console.log(`wasm_vec_b2_norm=${vecBool.join(",")}`);
e.octo_free(vecBoolOut);

const vecRowsOut = e.octo_alloc(16n);
const vecRowsInput = e.octo_alloc(48n);
for (const [index, row] of [[1, 2, 3], [4, 5, 6]].entries()) {
  for (const [lane, value] of row.entries()) {
    dv().setBigInt64(Number(vecRowsInput) + index * 24 + lane * 8, BigInt(value), true);
  }
}
e.wasm_vec_rows_echo(vecRowsOut, vecRowsInput, 2n);
const vecRows = readCList(vecRowsOut);
const vecRowsText = [];
for (let index = 0; index < vecRows.len; index += 1) {
  const base = vecRows.ptr + index * 24;
  vecRowsText.push(
    [0, 1, 2].map((lane) =>
      Number(dv().getBigInt64(base + lane * 8, true)),
    ).join(","),
  );
}
const vecRowsRendered = `${vecRows.len}:${vecRowsText.join(";")}`;
check(vecRowsRendered === "2:1,2,3;4,5,6", `vec rows echo ${vecRowsRendered}`);
console.log(`wasm_vec_rows_echo=${vecRowsRendered}`);
e.octo_free(vecRows.ptr);
e.octo_free(vecRowsOut);

function readCTuple3(out) {
  const base = Number(out);
  return [
    Number(dv().getBigInt64(base, true)),
    Number(dv().getBigInt64(base + 8, true)),
    Number(dv().getBigInt64(base + 16, true)),
  ];
}

function readCTuple4(out) {
  const base = Number(out);
  return [
    Number(dv().getBigInt64(base, true)),
    Number(dv().getBigInt64(base + 8, true)),
    Number(dv().getBigInt64(base + 16, true)),
    Number(dv().getBigInt64(base + 24, true)),
  ];
}

const tuple3NextOut = e.octo_alloc(24n);
e.wasm_tuple3_next(tuple3NextOut, 4n, 1n, 9n);
const tuple3NextNorm = readCTuple3(tuple3NextOut);
check(
  tuple3NextNorm[0] === 5 && tuple3NextNorm[1] === 0 && tuple3NextNorm[2] === 8,
  `tuple3 next norm ${tuple3NextNorm}`,
);
console.log(`wasm_tuple3_next_norm=${tuple3NextNorm.join(",")}`);
e.octo_free(tuple3NextOut);

const tuple3MakeOut = e.octo_alloc(24n);
e.wasm_tuple3_make(tuple3MakeOut);
const tuple3Made = readCTuple3(tuple3MakeOut);
check(
  tuple3Made[0] === 7 && tuple3Made[1] === 1 && tuple3Made[2] === -3,
  `tuple3 make ${tuple3Made}`,
);
console.log(`wasm_tuple3_make=${tuple3Made.join(",")}`);
e.octo_free(tuple3MakeOut);

const tuple4MakeOut = e.octo_alloc(32n);
e.wasm_tuple4_make(tuple4MakeOut);
const tuple4Made = readCTuple4(tuple4MakeOut);
check(
  tuple4Made[0] === 11 && tuple4Made[1] === 1 && tuple4Made[2] === -4 && tuple4Made[3] === 0,
  `tuple4 make ${tuple4Made}`,
);
console.log(`wasm_tuple4_make=${tuple4Made.join(",")}`);
e.octo_free(tuple4MakeOut);

const tuple4RowsEchoOut = e.octo_alloc(16n);
const tuple4RowsEchoInput = e.octo_alloc(64n);
dv().setBigInt64(Number(tuple4RowsEchoInput), 4n, true);
dv().setBigInt64(Number(tuple4RowsEchoInput) + 8, 0n, true);
dv().setBigInt64(Number(tuple4RowsEchoInput) + 16, -5n, true);
dv().setBigInt64(Number(tuple4RowsEchoInput) + 24, 9n, true);
dv().setBigInt64(Number(tuple4RowsEchoInput) + 32, 1n, true);
dv().setBigInt64(Number(tuple4RowsEchoInput) + 40, 1n, true);
dv().setBigInt64(Number(tuple4RowsEchoInput) + 48, 2n, true);
dv().setBigInt64(Number(tuple4RowsEchoInput) + 56, 0n, true);
e.wasm_tuple4_rows_echo(tuple4RowsEchoOut, tuple4RowsEchoInput, 2n);
const tuple4RowsEcho = readCList(tuple4RowsEchoOut);
const tuple4RowsEchoText = [];
for (let index = 0; index < tuple4RowsEcho.len; index += 1) {
  const base = tuple4RowsEcho.ptr + index * 32;
  tuple4RowsEchoText.push([
    Number(dv().getBigInt64(base, true)),
    Number(dv().getBigInt64(base + 8, true)),
    Number(dv().getBigInt64(base + 16, true)),
    Number(dv().getBigInt64(base + 24, true)),
  ]);
}
const tuple4RowsEchoRendered = `${tuple4RowsEcho.len}:${tuple4RowsEchoText
  .map((row) => `[${row.join(",")}]`)
  .join(";")}`;
check(
  tuple4RowsEchoRendered === "2:[4,0,-5,1];[1,1,2,0]",
  `tuple4 rows echo ${tuple4RowsEchoRendered}`,
);
console.log(`wasm_tuple4_rows_echo=${tuple4RowsEchoRendered}`);
if (tuple4RowsEcho.ptr) e.octo_free(tuple4RowsEcho.ptr);
e.octo_free(tuple4RowsEchoOut);

const tuple3RowsMakeOut = e.octo_alloc(16n);
e.wasm_tuple3_rows_make(tuple3RowsMakeOut);
const tuple3RowsMake = readCList(tuple3RowsMakeOut);
const tuple3RowsMakeText = [];
for (let index = 0; index < tuple3RowsMake.len; index += 1) {
  const base = tuple3RowsMake.ptr + index * 24;
  tuple3RowsMakeText.push([
    Number(dv().getBigInt64(base, true)),
    Number(dv().getBigInt64(base + 8, true)),
    Number(dv().getBigInt64(base + 16, true)),
  ]);
}
const tuple3RowsMakeRendered = `${tuple3RowsMake.len}:${tuple3RowsMakeText
  .map((row) => `[${row.join(",")}]`)
  .join(";")}`;
check(
  tuple3RowsMakeRendered === "2:[1,1,2];[-4,0,5]",
  `tuple3 rows make ${tuple3RowsMakeRendered}`,
);
console.log(`wasm_tuple3_rows_make=${tuple3RowsMakeRendered}`);
if (tuple3RowsMake.ptr) e.octo_free(tuple3RowsMake.ptr);
e.octo_free(tuple3RowsMakeOut);

function readCWide(out) {
  const base = Number(out);
  return [0, 1, 2, 3, 4].map((word) =>
    Number(dv().getBigInt64(base + word * 8, true)),
  );
}

const wideNextOut = e.octo_alloc(40n);
e.wasm_wide_next(wideNextOut, 1n, 3n, 5n, 99n, 88n);
const wideNextPair = readCWide(wideNextOut);
check(
  wideNextPair.join(",") === "2,1,4,7,0",
  `wide next pair ${wideNextPair}`,
);
console.log(`wasm_wide_next_pair_norm=${wideNextPair.join(",")}`);
e.wasm_wide_next(wideNextOut, 2n, 1n, -2n, 9n, 0n);
const wideNextTriple = readCWide(wideNextOut);
check(
  wideNextTriple.join(",") === "3,-2,0,8,1",
  `wide next triple ${wideNextTriple}`,
);
console.log(`wasm_wide_next_triple=${wideNextTriple.join(",")}`);
e.wasm_wide_next(wideNextOut, 3n, 4n, 0n, -5n, 1n);
const wideNextQuad = readCWide(wideNextOut);
check(
  wideNextQuad.join(",") === "3,5,1,-5,0",
  `wide next quad ${wideNextQuad}`,
);
console.log(`wasm_wide_next_quad=${wideNextQuad.join(",")}`);
e.wasm_wide_next(wideNextOut, 9n, 6n, 0n, 2n, 0n);
const wideNextBad = readCWide(wideNextOut);
check(
  wideNextBad.join(",") === "3,7,1,2,1",
  `wide next bad ${wideNextBad}`,
);
console.log(`wasm_wide_next_bad=${wideNextBad.join(",")}`);
e.octo_free(wideNextOut);

const wideMakeOut = e.octo_alloc(40n);
e.wasm_wide_make(wideMakeOut);
const wideMade = readCWide(wideMakeOut);
check(wideMade.join(",") === "3,7,1,-3,0", `wide make ${wideMade}`);
console.log(`wasm_wide_make=${wideMade.join(",")}`);
e.octo_free(wideMakeOut);

const wideRowsEchoOut = e.octo_alloc(16n);
const wideRowsEchoInput = e.octo_alloc(160n);
const wideRowsEchoRaw = [
  [0, 0, 0, 0, 0],
  [1, 1, 5, 99, 99],
  [2, 0, 2, 3, 7],
  [3, 4, 5, -1, 0],
];
for (const [index, row] of wideRowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(Number(wideRowsEchoInput) + index * 40 + word * 8, BigInt(value), true);
  }
}
e.wasm_wide_rows_echo(wideRowsEchoOut, wideRowsEchoInput, 4n);
const wideRowsEcho = readCList(wideRowsEchoOut);
const wideRowsEchoText = [];
for (let index = 0; index < wideRowsEcho.len; index += 1) {
  const base = wideRowsEcho.ptr + index * 40;
  wideRowsEchoText.push(
    [0, 1, 2, 3, 4].map((word) =>
      Number(dv().getBigInt64(base + word * 8, true)),
    ),
  );
}
const wideRowsEchoRendered = `${wideRowsEcho.len}:${wideRowsEchoText
  .map((row) => `[${row.join(",")}]`)
  .join(";")}`;
check(
  wideRowsEchoRendered === "4:[0,0,0,0,0];[1,1,1,0,0];[2,0,2,3,0];[3,4,1,-1,0]",
  `wide rows echo ${wideRowsEchoRendered}`,
);
console.log(`wasm_wide_rows_echo=${wideRowsEchoRendered}`);
if (wideRowsEcho.ptr) e.octo_free(wideRowsEcho.ptr);
e.octo_free(wideRowsEchoOut);

const wideRowsMakeOut = e.octo_alloc(16n);
e.wasm_wide_rows_make(wideRowsMakeOut);
const wideRowsMake = readCList(wideRowsMakeOut);
const wideRowsMakeText = [];
for (let index = 0; index < wideRowsMake.len; index += 1) {
  const base = wideRowsMake.ptr + index * 40;
  wideRowsMakeText.push(
    [0, 1, 2, 3, 4].map((word) =>
      Number(dv().getBigInt64(base + word * 8, true)),
    ),
  );
}
const wideRowsMakeRendered = `${wideRowsMake.len}:${wideRowsMakeText
  .map((row) => `[${row.join(",")}]`)
  .join(";")}`;
check(
  wideRowsMakeRendered === "4:[0,0,0,0,0];[1,1,1,0,0];[2,0,2,3,0];[3,4,1,5,0]",
  `wide rows make ${wideRowsMakeRendered}`,
);
console.log(`wasm_wide_rows_make=${wideRowsMakeRendered}`);
if (wideRowsMake.ptr) e.octo_free(wideRowsMake.ptr);
e.octo_free(wideRowsMakeOut);

function readCWideRow(out) {
  const base = Number(out);
  return [0, 1, 2, 3, 4, 5].map((word) =>
    Number(dv().getBigInt64(base + word * 8, true)),
  );
}

function readCWideRowList(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 48;
    rows.push(
      [0, 1, 2, 3, 4, 5].map((word) =>
        Number(dv().getBigInt64(base + word * 8, true)),
      ),
    );
  }
  return `${list.len}:${rows.map((row) => `[${row.join(",")}]`).join(";")}`;
}

const wideOptOut = e.octo_alloc(48n);
e.wasm_wide_opt_make(wideOptOut);
const wideOptMade = readCWideRow(wideOptOut);
check(wideOptMade.join(",") === "0,3,7,1,-3,0", `wide opt make ${wideOptMade}`);
console.log(`wasm_wide_opt_make=${wideOptMade.join(",")}`);
e.wasm_wide_opt_none(wideOptOut);
const wideOptNone = readCWideRow(wideOptOut);
check(wideOptNone.join(",") === "1,0,0,0,0,0", `wide opt none ${wideOptNone}`);
console.log(`wasm_wide_opt_none=${wideOptNone.join(",")}`);
e.wasm_wide_opt_echo(wideOptOut, 0n, 2n, 9n, -2n, 4n, 77n);
const wideOptTriple = readCWideRow(wideOptOut);
check(
  wideOptTriple.join(",") === "0,2,1,-2,4,0",
  `wide opt triple ${wideOptTriple}`,
);
console.log(`wasm_wide_opt_echo_triple=${wideOptTriple.join(",")}`);
e.wasm_wide_opt_echo(wideOptOut, 7n, 1n, 5n, 1n, 2n, 3n);
const wideOptBadOuter = readCWideRow(wideOptOut);
check(
  wideOptBadOuter.join(",") === "1,0,0,0,0,0",
  `wide opt bad outer ${wideOptBadOuter}`,
);
console.log(`wasm_wide_opt_echo_bad_outer=${wideOptBadOuter.join(",")}`);
e.wasm_wide_opt_echo(wideOptOut, 0n, 9n, 2n, 0n, -5n, 3n);
const wideOptBadInner = readCWideRow(wideOptOut);
check(
  wideOptBadInner.join(",") === "0,3,2,0,-5,1",
  `wide opt bad inner ${wideOptBadInner}`,
);
console.log(`wasm_wide_opt_echo_bad_inner=${wideOptBadInner.join(",")}`);
e.octo_free(wideOptOut);

const wideResOut = e.octo_alloc(48n);
e.wasm_wide_res_ok(wideResOut);
const wideResOk = readCWideRow(wideResOut);
check(wideResOk.join(",") === "0,2,1,-2,8,0", `wide res ok ${wideResOk}`);
console.log(`wasm_wide_res_ok=${wideResOk.join(",")}`);
e.wasm_wide_res_err(wideResOut);
const wideResErr = readCWideRow(wideResOut);
check(wideResErr.join(",") === "1,2,1,-4,9,0", `wide res err ${wideResErr}`);
console.log(`wasm_wide_res_err=${wideResErr.join(",")}`);
e.wasm_wide_res_echo(wideResOut, 2n, 2n, 5n, -7n, 8n, 99n);
const wideResBadOuter = readCWideRow(wideResOut);
check(
  wideResBadOuter.join(",") === "1,2,1,-7,8,0",
  `wide res bad outer ${wideResBadOuter}`,
);
console.log(`wasm_wide_res_echo_bad_outer=${wideResBadOuter.join(",")}`);
e.wasm_wide_res_echo(wideResOut, 0n, 9n, 0n, 4n, -2n, 7n);
const wideResBadInner = readCWideRow(wideResOut);
check(
  wideResBadInner.join(",") === "0,3,0,1,-2,1",
  `wide res bad inner ${wideResBadInner}`,
);
console.log(`wasm_wide_res_echo_bad_inner=${wideResBadInner.join(",")}`);
e.octo_free(wideResOut);

const wideOptRowsEchoOut = e.octo_alloc(16n);
const wideOptRowsEchoInput = e.octo_alloc(144n);
const wideOptRowsEchoRaw = [
  [0, 1, 1, 1, 99, 99],
  [1, 2, 3, 4, 5, 6],
  [0, 9, 4, 0, -5, 2],
];
for (const [index, row] of wideOptRowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(Number(wideOptRowsEchoInput) + index * 48 + word * 8, BigInt(value), true);
  }
}
e.wasm_wide_opt_rows_echo(wideOptRowsEchoOut, wideOptRowsEchoInput, 3n);
const wideOptRowsEcho = readCList(wideOptRowsEchoOut);
const wideOptRowsEchoRendered = readCWideRowList(wideOptRowsEcho);
check(
  wideOptRowsEchoRendered === "3:[0,1,1,1,0,0];[1,0,0,0,0,0];[0,3,4,0,-5,1]",
  `wide opt rows echo ${wideOptRowsEchoRendered}`,
);
console.log(`wasm_wide_opt_rows_echo=${wideOptRowsEchoRendered}`);
if (wideOptRowsEcho.ptr) e.octo_free(wideOptRowsEcho.ptr);
e.octo_free(wideOptRowsEchoOut);

const wideOptRowsMakeOut = e.octo_alloc(16n);
e.wasm_wide_opt_rows_make(wideOptRowsMakeOut);
const wideOptRowsMake = readCList(wideOptRowsMakeOut);
const wideOptRowsMakeRendered = readCWideRowList(wideOptRowsMake);
check(
  wideOptRowsMakeRendered === "3:[0,1,1,1,0,0];[1,0,0,0,0,0];[0,3,4,1,5,0]",
  `wide opt rows make ${wideOptRowsMakeRendered}`,
);
console.log(`wasm_wide_opt_rows_make=${wideOptRowsMakeRendered}`);
if (wideOptRowsMake.ptr) e.octo_free(wideOptRowsMake.ptr);
e.octo_free(wideOptRowsMakeOut);

const wideResRowsEchoOut = e.octo_alloc(16n);
const wideResRowsEchoInput = e.octo_alloc(96n);
const wideResRowsEchoRaw = [
  [0, 2, 0, 6, 7, 8],
  [5, 2, 9, 1, -3, 4],
];
for (const [index, row] of wideResRowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(Number(wideResRowsEchoInput) + index * 48 + word * 8, BigInt(value), true);
  }
}
e.wasm_wide_res_rows_echo(wideResRowsEchoOut, wideResRowsEchoInput, 2n);
const wideResRowsEcho = readCList(wideResRowsEchoOut);
const wideResRowsEchoRendered = readCWideRowList(wideResRowsEcho);
check(
  wideResRowsEchoRendered === "2:[0,2,0,6,7,0];[1,2,1,1,-3,0]",
  `wide res rows echo ${wideResRowsEchoRendered}`,
);
console.log(`wasm_wide_res_rows_echo=${wideResRowsEchoRendered}`);
if (wideResRowsEcho.ptr) e.octo_free(wideResRowsEcho.ptr);
e.octo_free(wideResRowsEchoOut);

const wideResRowsMakeOut = e.octo_alloc(16n);
e.wasm_wide_res_rows_make(wideResRowsMakeOut);
const wideResRowsMake = readCList(wideResRowsMakeOut);
const wideResRowsMakeRendered = readCWideRowList(wideResRowsMake);
check(
  wideResRowsMakeRendered === "3:[0,3,2,0,-3,1];[1,1,7,1,0,0];[1,2,0,8,9,0]",
  `wide res rows make ${wideResRowsMakeRendered}`,
);
console.log(`wasm_wide_res_rows_make=${wideResRowsMakeRendered}`);
if (wideResRowsMake.ptr) e.octo_free(wideResRowsMake.ptr);
e.octo_free(wideResRowsMakeOut);


// D420: wide scalar struct Option/Result rows (5 words) and wide scalar
// tuple Option/Result rows (4 words).
function readCWordsRow(out, words) {
  const base = Number(out);
  return Array.from({ length: words }, (_, index) =>
    Number(dv().getBigInt64(base + index * 8, true)),
  );
}

function readCWordsRowList(list, words) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * words * 8;
    rows.push(
      Array.from({ length: words }, (_, word) =>
        Number(dv().getBigInt64(base + word * 8, true)),
      ),
    );
  }
  return `${list.len}:${rows.map((row) => `[${row.join(",")}]`).join(";")}`;
}

const wstructOptOut = e.octo_alloc(40n);
e.wasm_wstruct_opt_make(wstructOptOut);
const wstructOptMade = readCWordsRow(wstructOptOut, 5);
check(wstructOptMade.join(",") === "0,7,1,-3,0", `wstruct opt make ${wstructOptMade}`);
console.log(`wasm_wstruct_opt_make=${wstructOptMade.join(",")}`);
e.wasm_wstruct_opt_none(wstructOptOut);
const wstructOptNone = readCWordsRow(wstructOptOut, 5);
check(wstructOptNone.join(",") === "1,0,0,0,0", `wstruct opt none ${wstructOptNone}`);
console.log(`wasm_wstruct_opt_none=${wstructOptNone.join(",")}`);
e.wasm_wstruct_opt_echo(wstructOptOut, 0n, 9n, 2n, -2n, 5n);
const wstructOptSome = readCWordsRow(wstructOptOut, 5);
check(wstructOptSome.join(",") === "0,9,1,-2,1", `wstruct opt some ${wstructOptSome}`);
console.log(`wasm_wstruct_opt_echo_some=${wstructOptSome.join(",")}`);
e.wasm_wstruct_opt_echo(wstructOptOut, 7n, 5n, 1n, 2n, 3n);
const wstructOptBad = readCWordsRow(wstructOptOut, 5);
check(wstructOptBad.join(",") === "1,0,0,0,0", `wstruct opt bad ${wstructOptBad}`);
console.log(`wasm_wstruct_opt_echo_bad_outer=${wstructOptBad.join(",")}`);
e.octo_free(wstructOptOut);

const wstructResOut = e.octo_alloc(40n);
e.wasm_wstruct_res_ok(wstructResOut);
const wstructResOk = readCWordsRow(wstructResOut, 5);
check(wstructResOk.join(",") === "0,1,0,2,1", `wstruct res ok ${wstructResOk}`);
console.log(`wasm_wstruct_res_ok=${wstructResOk.join(",")}`);
e.wasm_wstruct_res_err(wstructResOut);
const wstructResErr = readCWordsRow(wstructResOut, 5);
check(wstructResErr.join(",") === "1,-4,1,9,0", `wstruct res err ${wstructResErr}`);
console.log(`wasm_wstruct_res_err=${wstructResErr.join(",")}`);
e.wasm_wstruct_res_echo(wstructResOut, 2n, 5n, -7n, 8n, 99n);
const wstructResEcho = readCWordsRow(wstructResOut, 5);
check(wstructResEcho.join(",") === "1,5,1,8,0", `wstruct res echo ${wstructResEcho}`);
console.log(`wasm_wstruct_res_echo_err=${wstructResEcho.join(",")}`);
e.octo_free(wstructResOut);

const wstructOptRowsEchoOut = e.octo_alloc(16n);
const wstructOptRowsEchoInput = e.octo_alloc(120n);
const wstructOptRowsEchoRaw = [
  [0, 1, 1, 99, 99],
  [1, 2, 3, 4, 5],
  [0, 9, 4, 0, -5],
];
for (const [index, row] of wstructOptRowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(Number(wstructOptRowsEchoInput) + index * 40 + word * 8, BigInt(value), true);
  }
}
e.wasm_wstruct_opt_rows_echo(wstructOptRowsEchoOut, wstructOptRowsEchoInput, 3n);
const wstructOptRowsEcho = readCList(wstructOptRowsEchoOut);
const wstructOptRowsEchoRendered = readCWordsRowList(wstructOptRowsEcho, 5);
check(
  wstructOptRowsEchoRendered === "3:[0,1,1,99,1];[1,0,0,0,0];[0,9,1,0,1]",
  `wstruct opt rows echo ${wstructOptRowsEchoRendered}`,
);
console.log(`wasm_wstruct_opt_rows_echo=${wstructOptRowsEchoRendered}`);
if (wstructOptRowsEcho.ptr) e.octo_free(wstructOptRowsEcho.ptr);
e.octo_free(wstructOptRowsEchoOut);

const wstructOptRowsMakeOut = e.octo_alloc(16n);
e.wasm_wstruct_opt_rows_make(wstructOptRowsMakeOut);
const wstructOptRowsMake = readCList(wstructOptRowsMakeOut);
const wstructOptRowsMakeRendered = readCWordsRowList(wstructOptRowsMake, 5);
check(
  wstructOptRowsMakeRendered === "2:[0,1,1,2,0];[1,0,0,0,0]",
  `wstruct opt rows make ${wstructOptRowsMakeRendered}`,
);
console.log(`wasm_wstruct_opt_rows_make=${wstructOptRowsMakeRendered}`);
if (wstructOptRowsMake.ptr) e.octo_free(wstructOptRowsMake.ptr);
e.octo_free(wstructOptRowsMakeOut);

const wstructResRowsEchoOut = e.octo_alloc(16n);
const wstructResRowsEchoInput = e.octo_alloc(80n);
const wstructResRowsEchoRaw = [
  [0, 2, 0, 6, 7],
  [5, 2, 9, 1, -3],
];
for (const [index, row] of wstructResRowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(Number(wstructResRowsEchoInput) + index * 40 + word * 8, BigInt(value), true);
  }
}
e.wasm_wstruct_res_rows_echo(wstructResRowsEchoOut, wstructResRowsEchoInput, 2n);
const wstructResRowsEcho = readCList(wstructResRowsEchoOut);
const wstructResRowsEchoRendered = readCWordsRowList(wstructResRowsEcho, 5);
check(
  wstructResRowsEchoRendered === "2:[0,2,0,6,1];[1,2,1,1,0]",
  `wstruct res rows echo ${wstructResRowsEchoRendered}`,
);
console.log(`wasm_wstruct_res_rows_echo=${wstructResRowsEchoRendered}`);
if (wstructResRowsEcho.ptr) e.octo_free(wstructResRowsEcho.ptr);
e.octo_free(wstructResRowsEchoOut);

const wstructResRowsMakeOut = e.octo_alloc(16n);
e.wasm_wstruct_res_rows_make(wstructResRowsMakeOut);
const wstructResRowsMake = readCList(wstructResRowsMakeOut);
const wstructResRowsMakeRendered = readCWordsRowList(wstructResRowsMake, 5);
check(
  wstructResRowsMakeRendered === "2:[0,2,0,-3,1];[1,7,1,0,0]",
  `wstruct res rows make ${wstructResRowsMakeRendered}`,
);
console.log(`wasm_wstruct_res_rows_make=${wstructResRowsMakeRendered}`);
if (wstructResRowsMake.ptr) e.octo_free(wstructResRowsMake.ptr);
e.octo_free(wstructResRowsMakeOut);

const wtupleOptOut = e.octo_alloc(32n);
e.wasm_wtuple_opt_make(wtupleOptOut);
const wtupleOptMade = readCWordsRow(wtupleOptOut, 4);
check(wtupleOptMade.join(",") === "0,7,1,-3", `wtuple opt make ${wtupleOptMade}`);
console.log(`wasm_wtuple_opt_make=${wtupleOptMade.join(",")}`);
e.wasm_wtuple_opt_none(wtupleOptOut);
const wtupleOptNone = readCWordsRow(wtupleOptOut, 4);
check(wtupleOptNone.join(",") === "1,0,0,0", `wtuple opt none ${wtupleOptNone}`);
console.log(`wasm_wtuple_opt_none=${wtupleOptNone.join(",")}`);
e.wasm_wtuple_opt_echo(wtupleOptOut, 0n, 9n, 2n, -3n);
const wtupleOptSome = readCWordsRow(wtupleOptOut, 4);
check(wtupleOptSome.join(",") === "0,9,1,-3", `wtuple opt some ${wtupleOptSome}`);
console.log(`wasm_wtuple_opt_echo_some=${wtupleOptSome.join(",")}`);
e.octo_free(wtupleOptOut);

const wtupleResOut = e.octo_alloc(32n);
e.wasm_wtuple_res_ok(wtupleResOut);
const wtupleResOk = readCWordsRow(wtupleResOut, 4);
check(wtupleResOk.join(",") === "0,1,0,2", `wtuple res ok ${wtupleResOk}`);
console.log(`wasm_wtuple_res_ok=${wtupleResOk.join(",")}`);
e.wasm_wtuple_res_err(wtupleResOut);
const wtupleResErr = readCWordsRow(wtupleResOut, 4);
check(wtupleResErr.join(",") === "1,1,-4,0", `wtuple res err ${wtupleResErr}`);
console.log(`wasm_wtuple_res_err=${wtupleResErr.join(",")}`);
e.wasm_wtuple_res_echo(wtupleResOut, 5n, 1n, -7n, 99n);
const wtupleResEcho = readCWordsRow(wtupleResOut, 4);
check(wtupleResEcho.join(",") === "1,1,-7,0", `wtuple res echo ${wtupleResEcho}`);
console.log(`wasm_wtuple_res_echo_err=${wtupleResEcho.join(",")}`);
e.octo_free(wtupleResOut);

const wtupleOptRowsEchoOut = e.octo_alloc(16n);
const wtupleOptRowsEchoInput = e.octo_alloc(96n);
const wtupleOptRowsEchoRaw = [
  [0, 1, 1, 99],
  [1, 2, 3, 4],
  [0, 9, 4, -5],
];
for (const [index, row] of wtupleOptRowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(Number(wtupleOptRowsEchoInput) + index * 32 + word * 8, BigInt(value), true);
  }
}
e.wasm_wtuple_opt_rows_echo(wtupleOptRowsEchoOut, wtupleOptRowsEchoInput, 3n);
const wtupleOptRowsEcho = readCList(wtupleOptRowsEchoOut);
const wtupleOptRowsEchoRendered = readCWordsRowList(wtupleOptRowsEcho, 4);
check(
  wtupleOptRowsEchoRendered === "3:[0,1,1,99];[1,0,0,0];[0,9,1,-5]",
  `wtuple opt rows echo ${wtupleOptRowsEchoRendered}`,
);
console.log(`wasm_wtuple_opt_rows_echo=${wtupleOptRowsEchoRendered}`);
if (wtupleOptRowsEcho.ptr) e.octo_free(wtupleOptRowsEcho.ptr);
e.octo_free(wtupleOptRowsEchoOut);

const wtupleOptRowsMakeOut = e.octo_alloc(16n);
e.wasm_wtuple_opt_rows_make(wtupleOptRowsMakeOut);
const wtupleOptRowsMake = readCList(wtupleOptRowsMakeOut);
const wtupleOptRowsMakeRendered = readCWordsRowList(wtupleOptRowsMake, 4);
check(
  wtupleOptRowsMakeRendered === "2:[0,1,1,2];[1,0,0,0]",
  `wtuple opt rows make ${wtupleOptRowsMakeRendered}`,
);
console.log(`wasm_wtuple_opt_rows_make=${wtupleOptRowsMakeRendered}`);
if (wtupleOptRowsMake.ptr) e.octo_free(wtupleOptRowsMake.ptr);
e.octo_free(wtupleOptRowsMakeOut);

const wtupleResRowsEchoOut = e.octo_alloc(16n);
const wtupleResRowsEchoInput = e.octo_alloc(64n);
const wtupleResRowsEchoRaw = [
  [0, 2, 0, -3],
  [5, 1, 1, -9],
];
for (const [index, row] of wtupleResRowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(Number(wtupleResRowsEchoInput) + index * 32 + word * 8, BigInt(value), true);
  }
}
e.wasm_wtuple_res_rows_echo(wtupleResRowsEchoOut, wtupleResRowsEchoInput, 2n);
const wtupleResRowsEcho = readCList(wtupleResRowsEchoOut);
const wtupleResRowsEchoRendered = readCWordsRowList(wtupleResRowsEcho, 4);
check(
  wtupleResRowsEchoRendered === "2:[0,2,0,-3];[1,1,1,0]",
  `wtuple res rows echo ${wtupleResRowsEchoRendered}`,
);
console.log(`wasm_wtuple_res_rows_echo=${wtupleResRowsEchoRendered}`);
if (wtupleResRowsEcho.ptr) e.octo_free(wtupleResRowsEcho.ptr);
e.octo_free(wtupleResRowsEchoOut);

const wtupleResRowsMakeOut = e.octo_alloc(16n);
e.wasm_wtuple_res_rows_make(wtupleResRowsMakeOut);
const wtupleResRowsMake = readCList(wtupleResRowsMakeOut);
const wtupleResRowsMakeRendered = readCWordsRowList(wtupleResRowsMake, 4);
check(
  wtupleResRowsMakeRendered === "2:[0,2,0,-3];[1,1,7,0]",
  `wtuple res rows make ${wtupleResRowsMakeRendered}`,
);
console.log(`wasm_wtuple_res_rows_make=${wtupleResRowsMakeRendered}`);
if (wtupleResRowsMake.ptr) e.octo_free(wtupleResRowsMake.ptr);
e.octo_free(wtupleResRowsMakeOut);


// D421: scalar vector Option/Result C rows: Option[Vector[Int, 4]] and
// Result[Vector[Int, 4], Vector[Bool, 2]] rows are 5 words; one-lane
// Vector[Bool, 1] payloads are padded to 2 words (3-word rows).
function writeCWordsRow(base, values) {
  for (const [index, value] of values.entries()) {
    dv().setBigInt64(base + index * 8, BigInt(value), true);
  }
}

const voptOut = e.octo_alloc(40n);
e.wasm_vopt_make(voptOut);
const voptMade = readCWordsRow(voptOut, 5);
check(voptMade.join(",") === "0,7,-2,3,4", `vopt make ${voptMade}`);
console.log(`wasm_vopt_make=${voptMade.join(",")}`);
e.wasm_vopt_none(voptOut);
const voptNone = readCWordsRow(voptOut, 5);
check(voptNone.join(",") === "1,0,0,0,0", `vopt none ${voptNone}`);
console.log(`wasm_vopt_none=${voptNone.join(",")}`);
e.wasm_vopt_echo(voptOut, 0n, 9n, -2n, 3n, 4n);
const voptEcho = readCWordsRow(voptOut, 5);
check(voptEcho.join(",") === "0,9,-2,3,4", `vopt echo ${voptEcho}`);
console.log(`wasm_vopt_echo_some=${voptEcho.join(",")}`);
e.wasm_vopt_echo(voptOut, 7n, 1n, 2n, 3n, 4n);
const voptEchoBad = readCWordsRow(voptOut, 5);
check(voptEchoBad.join(",") === "1,0,0,0,0", `vopt echo bad outer ${voptEchoBad}`);
console.log(`wasm_vopt_echo_bad_outer=${voptEchoBad.join(",")}`);
e.octo_free(voptOut);

const vboolOut = e.octo_alloc(24n);
e.wasm_vbool_none(vboolOut);
const vboolNone = readCWordsRow(vboolOut, 3);
check(vboolNone.join(",") === "1,0,0", `vbool none ${vboolNone}`);
console.log(`wasm_vbool_none=${vboolNone.join(",")}`);
e.wasm_vbool_echo(vboolOut, 0n, 7n, 99n);
const vboolEcho = readCWordsRow(vboolOut, 3);
check(vboolEcho.join(",") === "0,1,0", `vbool echo ${vboolEcho}`);
console.log(`wasm_vbool_echo_true=${vboolEcho.join(",")}`);
e.wasm_vbool_echo(vboolOut, 0n, 0n, 99n);
const vboolEchoFalse = readCWordsRow(vboolOut, 3);
check(vboolEchoFalse.join(",") === "0,0,0", `vbool echo false ${vboolEchoFalse}`);
console.log(`wasm_vbool_echo_false=${vboolEchoFalse.join(",")}`);
e.wasm_vbool_echo(vboolOut, 5n, 1n, 0n);
const vboolEchoBad = readCWordsRow(vboolOut, 3);
check(vboolEchoBad.join(",") === "1,0,0", `vbool echo bad outer ${vboolEchoBad}`);
console.log(`wasm_vbool_echo_bad_outer=${vboolEchoBad.join(",")}`);
e.octo_free(vboolOut);

const vresOut = e.octo_alloc(40n);
e.wasm_vres_ok(vresOut);
const vresOk = readCWordsRow(vresOut, 5);
check(vresOk.join(",") === "0,1,2,3,4", `vres ok ${vresOk}`);
console.log(`wasm_vres_ok=${vresOk.join(",")}`);
e.wasm_vres_err(vresOut);
const vresErr = readCWordsRow(vresOut, 5);
check(vresErr.join(",") === "1,1,0,0,0", `vres err ${vresErr}`);
console.log(`wasm_vres_err=${vresErr.join(",")}`);
e.wasm_vres_echo(vresOut, 0n, 9n, -2n, 3n, 4n);
const vresEchoOk = readCWordsRow(vresOut, 5);
check(vresEchoOk.join(",") === "0,9,-2,3,4", `vres echo ok ${vresEchoOk}`);
console.log(`wasm_vres_echo_ok=${vresEchoOk.join(",")}`);
e.wasm_vres_echo(vresOut, 5n, 1n, 0n, 99n, 99n);
const vresEchoErr = readCWordsRow(vresOut, 5);
check(vresEchoErr.join(",") === "1,1,0,0,0", `vres echo err ${vresEchoErr}`);
console.log(`wasm_vres_echo_err=${vresEchoErr.join(",")}`);
e.wasm_vres_echo(vresOut, 1n, 7n, 0n, 99n, 99n);
const vresEchoErrNorm = readCWordsRow(vresOut, 5);
check(vresEchoErrNorm.join(",") === "1,1,0,0,0", `vres echo err norm ${vresEchoErrNorm}`);
console.log(`wasm_vres_echo_err_norm=${vresEchoErrNorm.join(",")}`);
e.octo_free(vresOut);

const vres11Out = e.octo_alloc(24n);
e.wasm_vres11_ok(vres11Out);
const vres11Ok = readCWordsRow(vres11Out, 3);
check(vres11Ok.join(",") === "0,1,0", `vres11 ok ${vres11Ok}`);
console.log(`wasm_vres11_ok=${vres11Ok.join(",")}`);
e.wasm_vres11_err(vres11Out);
const vres11Err = readCWordsRow(vres11Out, 3);
check(vres11Err.join(",") === "1,0,0", `vres11 err ${vres11Err}`);
console.log(`wasm_vres11_err=${vres11Err.join(",")}`);
e.wasm_vres11_echo(vres11Out, 0n, 7n, 99n);
const vres11EchoOk = readCWordsRow(vres11Out, 3);
check(vres11EchoOk.join(",") === "0,1,0", `vres11 echo ok ${vres11EchoOk}`);
console.log(`wasm_vres11_echo_ok=${vres11EchoOk.join(",")}`);
e.wasm_vres11_echo(vres11Out, 5n, 0n, 99n);
const vres11EchoErr = readCWordsRow(vres11Out, 3);
check(vres11EchoErr.join(",") === "1,0,0", `vres11 echo err ${vres11EchoErr}`);
console.log(`wasm_vres11_echo_err=${vres11EchoErr.join(",")}`);
e.octo_free(vres11Out);

const voptRowsEchoOut = e.octo_alloc(16n);
const voptRowsEchoInput = e.octo_alloc(120n);
writeCWordsRow(Number(voptRowsEchoInput), [0, 1, 2, 3, 4]);
writeCWordsRow(Number(voptRowsEchoInput) + 40, [1, 9, 9, 9, 9]);
writeCWordsRow(Number(voptRowsEchoInput) + 80, [5, -1, 2, -3, 4]);
e.wasm_vopt_rows_echo(voptRowsEchoOut, voptRowsEchoInput, 3n);
const voptRowsEcho = readCList(voptRowsEchoOut);
const voptRowsEchoRendered = readCWordsRowList(voptRowsEcho, 5);
check(
  voptRowsEchoRendered === "3:[0,1,2,3,4];[1,0,0,0,0];[1,0,0,0,0]",
  `vopt rows echo ${voptRowsEchoRendered}`,
);
console.log(`wasm_vopt_rows_echo=${voptRowsEchoRendered}`);
if (voptRowsEcho.ptr) e.octo_free(voptRowsEcho.ptr);
e.octo_free(voptRowsEchoOut);

const voptRowsMakeOut = e.octo_alloc(16n);
e.wasm_vopt_rows_make(voptRowsMakeOut);
const voptRowsMake = readCList(voptRowsMakeOut);
const voptRowsMakeRendered = readCWordsRowList(voptRowsMake, 5);
check(
  voptRowsMakeRendered === "2:[0,1,2,3,4];[1,0,0,0,0]",
  `vopt rows make ${voptRowsMakeRendered}`,
);
console.log(`wasm_vopt_rows_make=${voptRowsMakeRendered}`);
if (voptRowsMake.ptr) e.octo_free(voptRowsMake.ptr);
e.octo_free(voptRowsMakeOut);

const vboolRowsEchoOut = e.octo_alloc(16n);
const vboolRowsEchoInput = e.octo_alloc(72n);
writeCWordsRow(Number(vboolRowsEchoInput), [0, 7, 99]);
writeCWordsRow(Number(vboolRowsEchoInput) + 24, [1, 1, 1]);
writeCWordsRow(Number(vboolRowsEchoInput) + 48, [0, 0, 99]);
e.wasm_vbool_rows_echo(vboolRowsEchoOut, vboolRowsEchoInput, 3n);
const vboolRowsEcho = readCList(vboolRowsEchoOut);
const vboolRowsEchoRendered = readCWordsRowList(vboolRowsEcho, 3);
check(
  vboolRowsEchoRendered === "3:[0,1,0];[1,0,0];[0,0,0]",
  `vbool rows echo ${vboolRowsEchoRendered}`,
);
console.log(`wasm_vbool_rows_echo=${vboolRowsEchoRendered}`);
if (vboolRowsEcho.ptr) e.octo_free(vboolRowsEcho.ptr);
e.octo_free(vboolRowsEchoOut);

const vboolRowsMakeOut = e.octo_alloc(16n);
e.wasm_vbool_rows_make(vboolRowsMakeOut);
const vboolRowsMake = readCList(vboolRowsMakeOut);
const vboolRowsMakeRendered = readCWordsRowList(vboolRowsMake, 3);
check(
  vboolRowsMakeRendered === "2:[0,1,0];[1,0,0]",
  `vbool rows make ${vboolRowsMakeRendered}`,
);
console.log(`wasm_vbool_rows_make=${vboolRowsMakeRendered}`);
if (vboolRowsMake.ptr) e.octo_free(vboolRowsMake.ptr);
e.octo_free(vboolRowsMakeOut);

const vresRowsEchoOut = e.octo_alloc(16n);
const vresRowsEchoInput = e.octo_alloc(120n);
writeCWordsRow(Number(vresRowsEchoInput), [0, 2, 3, 4, 5]);
writeCWordsRow(Number(vresRowsEchoInput) + 40, [5, 7, 0, 99, 99]);
writeCWordsRow(Number(vresRowsEchoInput) + 80, [1, 0, 3, 99, 99]);
e.wasm_vres_rows_echo(vresRowsEchoOut, vresRowsEchoInput, 3n);
const vresRowsEcho = readCList(vresRowsEchoOut);
const vresRowsEchoRendered = readCWordsRowList(vresRowsEcho, 5);
check(
  vresRowsEchoRendered === "3:[0,2,3,4,5];[1,1,0,0,0];[1,0,1,0,0]",
  `vres rows echo ${vresRowsEchoRendered}`,
);
console.log(`wasm_vres_rows_echo=${vresRowsEchoRendered}`);
if (vresRowsEcho.ptr) e.octo_free(vresRowsEcho.ptr);
e.octo_free(vresRowsEchoOut);

const vresRowsMakeOut = e.octo_alloc(16n);
e.wasm_vres_rows_make(vresRowsMakeOut);
const vresRowsMake = readCList(vresRowsMakeOut);
const vresRowsMakeRendered = readCWordsRowList(vresRowsMake, 5);
check(
  vresRowsMakeRendered === "2:[0,1,2,3,4];[1,1,0,0,0]",
  `vres rows make ${vresRowsMakeRendered}`,
);
console.log(`wasm_vres_rows_make=${vresRowsMakeRendered}`);
if (vresRowsMake.ptr) e.octo_free(vresRowsMake.ptr);
e.octo_free(vresRowsMakeOut);

const vres11RowsEchoOut = e.octo_alloc(16n);
const vres11RowsEchoInput = e.octo_alloc(48n);
writeCWordsRow(Number(vres11RowsEchoInput), [0, 5, 99]);
writeCWordsRow(Number(vres11RowsEchoInput) + 24, [4, 0, 99]);
e.wasm_vres11_rows_echo(vres11RowsEchoOut, vres11RowsEchoInput, 2n);
const vres11RowsEcho = readCList(vres11RowsEchoOut);
const vres11RowsEchoRendered = readCWordsRowList(vres11RowsEcho, 3);
check(
  vres11RowsEchoRendered === "2:[0,1,0];[1,0,0]",
  `vres11 rows echo ${vres11RowsEchoRendered}`,
);
console.log(`wasm_vres11_rows_echo=${vres11RowsEchoRendered}`);
if (vres11RowsEcho.ptr) e.octo_free(vres11RowsEcho.ptr);
e.octo_free(vres11RowsEchoOut);

const vres11RowsMakeOut = e.octo_alloc(16n);
e.wasm_vres11_rows_make(vres11RowsMakeOut);
const vres11RowsMake = readCList(vres11RowsMakeOut);
const vres11RowsMakeRendered = readCWordsRowList(vres11RowsMake, 3);
check(
  vres11RowsMakeRendered === "2:[0,1,0];[1,0,0]",
  `vres11 rows make ${vres11RowsMakeRendered}`,
);
console.log(`wasm_vres11_rows_make=${vres11RowsMakeRendered}`);
if (vres11RowsMake.ptr) e.octo_free(vres11RowsMake.ptr);
e.octo_free(vres11RowsMakeOut);


// D422: direct nested scalar Option chain at depth 32 (previously capped at
// depth 31): rows carry 32 normalized tags followed by the payload word.
const opt32Out = e.octo_alloc(264n);
e.wasm_opt32_echo(opt32Out, ...Array(32).fill(0n), 42n);
const opt32Echo = readCWordsRow(opt32Out, 33);
check(
  opt32Echo.join(",") === `${Array(32).fill(0).join(",")},42`,
  `opt32 echo ${opt32Echo}`,
);
console.log(`wasm_opt32_echo=${opt32Echo.join(",")}`);
e.wasm_opt32_echo(opt32Out, 3n, ...Array(31).fill(9n), 77n);
const opt32None = readCWordsRow(opt32Out, 33);
check(
  opt32None.join(",") === `1${",0".repeat(32)}`,
  `opt32 none ${opt32None}`,
);
console.log(`wasm_opt32_echo_norm=${opt32None.join(",")}`);
e.wasm_opt32_echo(opt32Out, 0n, 0n, 0n, 1n, ...Array(28).fill(9n), 99n);
const opt32InnerNone = readCWordsRow(opt32Out, 33);
check(
  opt32InnerNone.join(",") === `0,0,0,1${",0".repeat(29)}`,
  `opt32 inner none ${opt32InnerNone}`,
);
console.log(`wasm_opt32_echo_inner_none=${opt32InnerNone.join(",")}`);
e.octo_free(opt32Out);

const opt32RowsEchoOut = e.octo_alloc(16n);
const opt32RowsEchoInput = e.octo_alloc(528n);
writeCWordsRow(Number(opt32RowsEchoInput), [...Array(32).fill(0), 7]);
writeCWordsRow(Number(opt32RowsEchoInput) + 264, [0, 0, 1, ...Array(29).fill(9), 99]);
e.wasm_opt32_rows_echo(opt32RowsEchoOut, opt32RowsEchoInput, 2n);
const opt32RowsEcho = readCList(opt32RowsEchoOut);
const opt32RowsEchoRendered = readCWordsRowList(opt32RowsEcho, 33);
check(
  opt32RowsEchoRendered ===
    `2:[${Array(32).fill(0).join(",")},7];[0,0,1${",0".repeat(30)}]`,
  `opt32 rows echo ${opt32RowsEchoRendered}`,
);
console.log(`wasm_opt32_rows_echo=${opt32RowsEchoRendered}`);
if (opt32RowsEcho.ptr) e.octo_free(opt32RowsEcho.ptr);
e.octo_free(opt32RowsEchoOut);

// D423: nested scalar structural tuples flatten to one C word per scalar leaf
// and recurse through standalones, list rows, Option/Result rows, and rows of
// Option/Result values.
const ntupOut = e.octo_alloc(32n);
e.wasm_ntup_echo(ntupOut, 5n, 7n, 9n);
const ntupEchoNorm = readCWordsRow(ntupOut, 3);
check(ntupEchoNorm.join(",") === "5,1,9", `ntup echo norm ${ntupEchoNorm}`);
console.log(`wasm_ntup_echo_norm=${ntupEchoNorm.join(",")}`);
e.wasm_ntup_echo(ntupOut, 1n, 0n, 2n);
const ntupEchoFalse = readCWordsRow(ntupOut, 3);
check(ntupEchoFalse.join(",") === "1,0,2", `ntup echo false ${ntupEchoFalse}`);
console.log(`wasm_ntup_echo_false=${ntupEchoFalse.join(",")}`);
e.wasm_ntup_make(ntupOut);
const ntupMade = readCWordsRow(ntupOut, 4);
check(ntupMade.join(",") === "7,1,0,-2", `ntup make ${ntupMade}`);
console.log(`wasm_ntup_make=${ntupMade.join(",")}`);
e.octo_free(ntupOut);

const ntupRowsEchoOut = e.octo_alloc(16n);
const ntupRowsEchoInput = e.octo_alloc(72n);
writeCWordsRow(Number(ntupRowsEchoInput), [3, 7, -2]);
writeCWordsRow(Number(ntupRowsEchoInput) + 24, [4, 0, 8]);
writeCWordsRow(Number(ntupRowsEchoInput) + 48, [9, 5, 1]);
e.wasm_ntup_rows_echo(ntupRowsEchoOut, ntupRowsEchoInput, 3n);
const ntupRowsEcho = readCList(ntupRowsEchoOut);
const ntupRowsEchoRendered = readCWordsRowList(ntupRowsEcho, 3);
check(
  ntupRowsEchoRendered === "3:[3,1,-2];[4,0,8];[9,1,1]",
  `ntup rows echo ${ntupRowsEchoRendered}`,
);
console.log(`wasm_ntup_rows_echo=${ntupRowsEchoRendered}`);
if (ntupRowsEcho.ptr) e.octo_free(ntupRowsEcho.ptr);
e.octo_free(ntupRowsEchoOut);

const ntupRowsMakeOut = e.octo_alloc(16n);
e.wasm_ntup_rows_make(ntupRowsMakeOut);
const ntupRowsMake = readCList(ntupRowsMakeOut);
const ntupRowsMakeRendered = readCWordsRowList(ntupRowsMake, 3);
check(
  ntupRowsMakeRendered === "2:[1,1,2];[-3,0,4]",
  `ntup rows make ${ntupRowsMakeRendered}`,
);
console.log(`wasm_ntup_rows_make=${ntupRowsMakeRendered}`);
if (ntupRowsMake.ptr) e.octo_free(ntupRowsMake.ptr);
e.octo_free(ntupRowsMakeOut);

const ntupOptOut = e.octo_alloc(32n);
e.wasm_ntup_opt_echo(ntupOptOut, 0n, 5n, 7n, 9n);
const ntupOptSome = readCWordsRow(ntupOptOut, 4);
check(ntupOptSome.join(",") === "0,5,1,9", `ntup opt some ${ntupOptSome}`);
console.log(`wasm_ntup_opt_echo_some=${ntupOptSome.join(",")}`);
e.wasm_ntup_opt_echo(ntupOptOut, 6n, 5n, 7n, 9n);
const ntupOptNone = readCWordsRow(ntupOptOut, 4);
check(ntupOptNone.join(",") === "1,0,0,0", `ntup opt none ${ntupOptNone}`);
console.log(`wasm_ntup_opt_echo_none=${ntupOptNone.join(",")}`);
e.wasm_ntup_opt_make(ntupOptOut);
const ntupOptMade = readCWordsRow(ntupOptOut, 4);
check(ntupOptMade.join(",") === "0,7,1,-3", `ntup opt make ${ntupOptMade}`);
console.log(`wasm_ntup_opt_make=${ntupOptMade.join(",")}`);
e.wasm_ntup_opt_none(ntupOptOut);
const ntupOptMadeNone = readCWordsRow(ntupOptOut, 4);
check(
  ntupOptMadeNone.join(",") === "1,0,0,0",
  `ntup opt none make ${ntupOptMadeNone}`,
);
console.log(`wasm_ntup_opt_none=${ntupOptMadeNone.join(",")}`);
e.octo_free(ntupOptOut);

const ntupResOut = e.octo_alloc(32n);
e.wasm_ntup_res_echo(ntupResOut, 0n, 1n, 7n, 2n);
const ntupResOk = readCWordsRow(ntupResOut, 4);
check(ntupResOk.join(",") === "0,1,1,2", `ntup res ok ${ntupResOk}`);
console.log(`wasm_ntup_res_echo_ok=${ntupResOk.join(",")}`);
e.wasm_ntup_res_echo(ntupResOut, 5n, 0n, 7n, 9n);
const ntupResErr = readCWordsRow(ntupResOut, 4);
check(ntupResErr.join(",") === "1,0,7,9", `ntup res err ${ntupResErr}`);
console.log(`wasm_ntup_res_echo_err=${ntupResErr.join(",")}`);
e.wasm_ntup_res_ok(ntupResOut);
const ntupResMadeOk = readCWordsRow(ntupResOut, 4);
check(ntupResMadeOk.join(",") === "0,1,0,2", `ntup res make ok ${ntupResMadeOk}`);
console.log(`wasm_ntup_res_ok=${ntupResMadeOk.join(",")}`);
e.wasm_ntup_res_err(ntupResOut);
const ntupResMadeErr = readCWordsRow(ntupResOut, 4);
check(
  ntupResMadeErr.join(",") === "1,1,-4,9",
  `ntup res make err ${ntupResMadeErr}`,
);
console.log(`wasm_ntup_res_err=${ntupResMadeErr.join(",")}`);
e.octo_free(ntupResOut);

const ntupOptRowsEchoOut = e.octo_alloc(16n);
const ntupOptRowsEchoInput = e.octo_alloc(96n);
const ntupOptRowsEchoRaw = [
  [0, 1, 7, 2],
  [1, 9, 9, 9],
  [0, 5, 0, 6],
];
for (const [index, row] of ntupOptRowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(Number(ntupOptRowsEchoInput) + index * 32 + word * 8, BigInt(value), true);
  }
}
e.wasm_ntup_opt_rows_echo(ntupOptRowsEchoOut, ntupOptRowsEchoInput, 3n);
const ntupOptRowsEcho = readCList(ntupOptRowsEchoOut);
const ntupOptRowsEchoRendered = readCWordsRowList(ntupOptRowsEcho, 4);
check(
  ntupOptRowsEchoRendered === "3:[0,1,1,2];[1,0,0,0];[0,5,0,6]",
  `ntup opt rows echo ${ntupOptRowsEchoRendered}`,
);
console.log(`wasm_ntup_opt_rows_echo=${ntupOptRowsEchoRendered}`);
if (ntupOptRowsEcho.ptr) e.octo_free(ntupOptRowsEcho.ptr);
e.octo_free(ntupOptRowsEchoOut);

const ntupOptRowsMakeOut = e.octo_alloc(16n);
e.wasm_ntup_opt_rows_make(ntupOptRowsMakeOut);
const ntupOptRowsMake = readCList(ntupOptRowsMakeOut);
const ntupOptRowsMakeRendered = readCWordsRowList(ntupOptRowsMake, 4);
check(
  ntupOptRowsMakeRendered === "2:[0,1,1,2];[1,0,0,0]",
  `ntup opt rows make ${ntupOptRowsMakeRendered}`,
);
console.log(`wasm_ntup_opt_rows_make=${ntupOptRowsMakeRendered}`);
if (ntupOptRowsMake.ptr) e.octo_free(ntupOptRowsMake.ptr);
e.octo_free(ntupOptRowsMakeOut);

const ntupResRowsEchoOut = e.octo_alloc(16n);
const ntupResRowsEchoInput = e.octo_alloc(64n);
const ntupResRowsEchoRaw = [
  [0, 2, 0, -3],
  [5, 1, 1, -9],
];
for (const [index, row] of ntupResRowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(Number(ntupResRowsEchoInput) + index * 32 + word * 8, BigInt(value), true);
  }
}
e.wasm_ntup_res_rows_echo(ntupResRowsEchoOut, ntupResRowsEchoInput, 2n);
const ntupResRowsEcho = readCList(ntupResRowsEchoOut);
const ntupResRowsEchoRendered = readCWordsRowList(ntupResRowsEcho, 4);
check(
  ntupResRowsEchoRendered === "2:[0,2,0,-3];[1,1,1,-9]",
  `ntup res rows echo ${ntupResRowsEchoRendered}`,
);
console.log(`wasm_ntup_res_rows_echo=${ntupResRowsEchoRendered}`);
if (ntupResRowsEcho.ptr) e.octo_free(ntupResRowsEcho.ptr);
e.octo_free(ntupResRowsEchoOut);

const ntupResRowsMakeOut = e.octo_alloc(16n);
e.wasm_ntup_res_rows_make(ntupResRowsMakeOut);
const ntupResRowsMake = readCList(ntupResRowsMakeOut);
const ntupResRowsMakeRendered = readCWordsRowList(ntupResRowsMake, 4);
check(
  ntupResRowsMakeRendered === "2:[0,2,0,-3];[1,1,7,4]",
  `ntup res rows make ${ntupResRowsMakeRendered}`,
);
console.log(`wasm_ntup_res_rows_make=${ntupResRowsMakeRendered}`);
if (ntupResRowsMake.ptr) e.octo_free(ntupResRowsMake.ptr);
e.octo_free(ntupResRowsMakeOut);

// D424: mixed plain scalar and enum-shaped scalar Result payloads and rows.
const mixedResOut = e.octo_alloc(24n);
e.wasm_mixed_res_ok(mixedResOut);
const mixedResOk = readCWordsRow(mixedResOut, 3);
check(mixedResOk.join(",") === "0,0,5", `mixed res ok ${mixedResOk}`);
console.log(`wasm_mixed_res_ok=${mixedResOk.join(",")}`);
e.wasm_mixed_res_none(mixedResOut);
const mixedResNone = readCWordsRow(mixedResOut, 3);
check(mixedResNone.join(",") === "0,1,0", `mixed res none ${mixedResNone}`);
console.log(`wasm_mixed_res_none=${mixedResNone.join(",")}`);
e.wasm_mixed_res_err(mixedResOut);
const mixedResErr = readCWordsRow(mixedResOut, 3);
check(mixedResErr.join(",") === "1,-7,0", `mixed res err ${mixedResErr}`);
console.log(`wasm_mixed_res_err=${mixedResErr.join(",")}`);
e.wasm_mixed_res_echo(mixedResOut, 0n, 0n, 9n);
const mixedResEchoSome = readCWordsRow(mixedResOut, 3);
check(mixedResEchoSome.join(",") === "0,0,9", `mixed res echo some ${mixedResEchoSome}`);
console.log(`wasm_mixed_res_echo_some=${mixedResEchoSome.join(",")}`);
e.wasm_mixed_res_echo(mixedResOut, 0n, 9n, 99n);
const mixedResEchoNone = readCWordsRow(mixedResOut, 3);
check(mixedResEchoNone.join(",") === "0,1,0", `mixed res echo none ${mixedResEchoNone}`);
console.log(`wasm_mixed_res_echo_none=${mixedResEchoNone.join(",")}`);
e.wasm_mixed_res_echo(mixedResOut, 5n, -4n, 99n);
const mixedResEchoErr = readCWordsRow(mixedResOut, 3);
check(mixedResEchoErr.join(",") === "1,-4,0", `mixed res echo err ${mixedResEchoErr}`);
console.log(`wasm_mixed_res_echo_err=${mixedResEchoErr.join(",")}`);
e.octo_free(mixedResOut);

const mixedWideOut = e.octo_alloc(48n);
e.wasm_mixed_wide_ok(mixedWideOut);
const mixedWideOk = readCWideRow(mixedWideOut);
check(mixedWideOk.join(",") === "0,3,4,1,-5,0", `mixed wide ok ${mixedWideOk}`);
console.log(`wasm_mixed_wide_ok=${mixedWideOk.join(",")}`);
e.wasm_mixed_wide_err(mixedWideOut);
const mixedWideErr = readCWideRow(mixedWideOut);
check(mixedWideErr.join(",") === "1,1,0,0,0,0", `mixed wide err ${mixedWideErr}`);
console.log(`wasm_mixed_wide_err=${mixedWideErr.join(",")}`);
e.wasm_mixed_wide_err_false(mixedWideOut);
const mixedWideErrFalse = readCWideRow(mixedWideOut);
check(mixedWideErrFalse.join(",") === "1,0,0,0,0,0", `mixed wide err false ${mixedWideErrFalse}`);
console.log(`wasm_mixed_wide_err_false=${mixedWideErrFalse.join(",")}`);
e.wasm_mixed_wide_echo(mixedWideOut, 0n, 2n, 1n, -2n, 8n, 99n);
const mixedWideEchoTriple = readCWideRow(mixedWideOut);
check(
  mixedWideEchoTriple.join(",") === "0,2,1,-2,8,0",
  `mixed wide echo triple ${mixedWideEchoTriple}`,
);
console.log(`wasm_mixed_wide_echo_triple=${mixedWideEchoTriple.join(",")}`);
e.wasm_mixed_wide_echo(mixedWideOut, 5n, 3n, 4n, 1n, -5n, 0n);
const mixedWideEchoErr = readCWideRow(mixedWideOut);
check(mixedWideEchoErr.join(",") === "1,1,0,0,0,0", `mixed wide echo err ${mixedWideEchoErr}`);
console.log(`wasm_mixed_wide_echo_bad_outer=${mixedWideEchoErr.join(",")}`);
e.octo_free(mixedWideOut);

const mixedIntWideOut = e.octo_alloc(48n);
e.wasm_mixed_int_wide_ok(mixedIntWideOut);
const mixedIntWideOk = readCWideRow(mixedIntWideOut);
check(mixedIntWideOk.join(",") === "0,-9,0,0,0,0", `mixed int wide ok ${mixedIntWideOk}`);
console.log(`wasm_mixed_int_wide_ok=${mixedIntWideOk.join(",")}`);
e.wasm_mixed_int_wide_err(mixedIntWideOut);
const mixedIntWideErr = readCWideRow(mixedIntWideOut);
check(mixedIntWideErr.join(",") === "1,3,4,1,-5,0", `mixed int wide err ${mixedIntWideErr}`);
console.log(`wasm_mixed_int_wide_err=${mixedIntWideErr.join(",")}`);
e.wasm_mixed_int_wide_echo(mixedIntWideOut, 0n, 12n, 99n, 99n, 99n, 99n);
const mixedIntWideEchoOk = readCWideRow(mixedIntWideOut);
check(mixedIntWideEchoOk.join(",") === "0,12,0,0,0,0", `mixed int wide echo ok ${mixedIntWideEchoOk}`);
console.log(`wasm_mixed_int_wide_echo_ok=${mixedIntWideEchoOk.join(",")}`);
e.wasm_mixed_int_wide_echo(mixedIntWideOut, 1n, 1n, 7n, 5n, 99n, 99n);
const mixedIntWideEchoErr = readCWideRow(mixedIntWideOut);
check(
  mixedIntWideEchoErr.join(",") === "1,1,7,1,0,0",
  `mixed int wide echo err ${mixedIntWideEchoErr}`,
);
console.log(`wasm_mixed_int_wide_echo_err=${mixedIntWideEchoErr.join(",")}`);
e.octo_free(mixedIntWideOut);

const mixedWideRowsEchoOut = e.octo_alloc(16n);
const mixedWideRowsEchoInput = e.octo_alloc(144n);
const mixedWideRowsEchoRaw = [
  [0, 2, 1, 6, 7, 99],
  [5, -3, 99, 99, 99, 99],
  [1, 0, 0, 0, 0, 0],
];
for (const [index, row] of mixedWideRowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(Number(mixedWideRowsEchoInput) + index * 48 + word * 8, BigInt(value), true);
  }
}
e.wasm_mixed_wide_rows_echo(mixedWideRowsEchoOut, mixedWideRowsEchoInput, 3n);
const mixedWideRowsEcho = readCList(mixedWideRowsEchoOut);
const mixedWideRowsEchoRendered = readCWordsRowList(mixedWideRowsEcho, 6);
check(
  mixedWideRowsEchoRendered === "3:[0,2,1,6,7,0];[1,-3,0,0,0,0];[1,0,0,0,0,0]",
  `mixed wide rows echo ${mixedWideRowsEchoRendered}`,
);
console.log(`wasm_mixed_wide_rows_echo=${mixedWideRowsEchoRendered}`);
if (mixedWideRowsEcho.ptr) e.octo_free(mixedWideRowsEcho.ptr);
e.octo_free(mixedWideRowsEchoOut);

const mixedWideRowsMakeOut = e.octo_alloc(16n);
e.wasm_mixed_wide_rows_make(mixedWideRowsMakeOut);
const mixedWideRowsMake = readCList(mixedWideRowsMakeOut);
const mixedWideRowsMakeRendered = readCWordsRowList(mixedWideRowsMake, 6);
check(
  mixedWideRowsMakeRendered === "3:[0,2,1,6,7,0];[1,-3,0,0,0,0];[1,0,0,0,0,0]",
  `mixed wide rows make ${mixedWideRowsMakeRendered}`,
);
console.log(`wasm_mixed_wide_rows_make=${mixedWideRowsMakeRendered}`);
if (mixedWideRowsMake.ptr) e.octo_free(mixedWideRowsMake.ptr);
e.octo_free(mixedWideRowsMakeOut);

const mixedIntRowsEchoOut = e.octo_alloc(16n);
const mixedIntRowsEchoInput = e.octo_alloc(96n);
const mixedIntRowsEchoRaw = [
  [5, 1, 7, 1, 0, 0],
  [0, 9, 99, 99, 99, 99],
];
for (const [index, row] of mixedIntRowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(Number(mixedIntRowsEchoInput) + index * 48 + word * 8, BigInt(value), true);
  }
}
e.wasm_mixed_int_rows_echo(mixedIntRowsEchoOut, mixedIntRowsEchoInput, 2n);
const mixedIntRowsEcho = readCList(mixedIntRowsEchoOut);
const mixedIntRowsEchoRendered = readCWordsRowList(mixedIntRowsEcho, 6);
check(
  mixedIntRowsEchoRendered === "2:[1,1,7,1,0,0];[0,9,0,0,0,0]",
  `mixed int rows echo ${mixedIntRowsEchoRendered}`,
);
console.log(`wasm_mixed_int_rows_echo=${mixedIntRowsEchoRendered}`);
if (mixedIntRowsEcho.ptr) e.octo_free(mixedIntRowsEcho.ptr);
e.octo_free(mixedIntRowsEchoOut);

const mixedIntRowsMakeOut = e.octo_alloc(16n);
e.wasm_mixed_int_rows_make(mixedIntRowsMakeOut);
const mixedIntRowsMake = readCList(mixedIntRowsMakeOut);
const mixedIntRowsMakeRendered = readCWordsRowList(mixedIntRowsMake, 6);
check(
  mixedIntRowsMakeRendered === "3:[0,2,0,0,0,0];[1,1,5,1,0,0];[1,2,0,8,9,0]",
  `mixed int rows make ${mixedIntRowsMakeRendered}`,
);
console.log(`wasm_mixed_int_rows_make=${mixedIntRowsMakeRendered}`);
if (mixedIntRowsMake.ptr) e.octo_free(mixedIntRowsMake.ptr);
e.octo_free(mixedIntRowsMakeOut);

const mixedResRowsEchoOut = e.octo_alloc(16n);
const mixedResRowsEchoInput = e.octo_alloc(72n);
const mixedResRowsEchoRaw = [
  [0, 0, 9],
  [0, 1, 99],
  [5, -4, 99],
];
for (const [index, row] of mixedResRowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(Number(mixedResRowsEchoInput) + index * 24 + word * 8, BigInt(value), true);
  }
}
e.wasm_mixed_res_rows_echo(mixedResRowsEchoOut, mixedResRowsEchoInput, 3n);
const mixedResRowsEcho = readCList(mixedResRowsEchoOut);
const mixedResRowsEchoRendered = readCWordsRowList(mixedResRowsEcho, 3);
check(
  mixedResRowsEchoRendered === "3:[0,0,9];[0,1,0];[1,-4,0]",
  `mixed res rows echo ${mixedResRowsEchoRendered}`,
);
console.log(`wasm_mixed_res_rows_echo=${mixedResRowsEchoRendered}`);
if (mixedResRowsEcho.ptr) e.octo_free(mixedResRowsEcho.ptr);
e.octo_free(mixedResRowsEchoOut);

const mixedResRowsMakeOut = e.octo_alloc(16n);
e.wasm_mixed_res_rows_make(mixedResRowsMakeOut);
const mixedResRowsMake = readCList(mixedResRowsMakeOut);
const mixedResRowsMakeRendered = readCWordsRowList(mixedResRowsMake, 3);
check(
  mixedResRowsMakeRendered === "3:[0,0,5];[0,1,0];[1,-7,0]",
  `mixed res rows make ${mixedResRowsMakeRendered}`,
);
console.log(`wasm_mixed_res_rows_make=${mixedResRowsMakeRendered}`);
if (mixedResRowsMake.ptr) e.octo_free(mixedResRowsMake.ptr);
e.octo_free(mixedResRowsMakeOut);

// D425: nested enum-shaped scalar Option/Result compositions.
const nested4Out = e.octo_alloc(32n);
e.wasm_nested_res_opt2_some(nested4Out);
const nestedResOpt2Some = readCWordsRow(nested4Out, 4);
check(nestedResOpt2Some.join(",") === "0,0,0,5", `nested res opt2 some ${nestedResOpt2Some}`);
console.log(`wasm_nested_res_opt2_some=${nestedResOpt2Some.join(",")}`);
e.wasm_nested_res_opt2_none_inner(nested4Out);
const nestedResOpt2NoneInner = readCWordsRow(nested4Out, 4);
check(
  nestedResOpt2NoneInner.join(",") === "0,0,1,0",
  `nested res opt2 none inner ${nestedResOpt2NoneInner}`,
);
console.log(`wasm_nested_res_opt2_none_inner=${nestedResOpt2NoneInner.join(",")}`);
e.wasm_nested_res_opt2_err(nested4Out);
const nestedResOpt2Err = readCWordsRow(nested4Out, 4);
check(nestedResOpt2Err.join(",") === "1,-7,0,0", `nested res opt2 err ${nestedResOpt2Err}`);
console.log(`wasm_nested_res_opt2_err=${nestedResOpt2Err.join(",")}`);
e.wasm_nested_res_opt2_echo(nested4Out, 0n, 0n, 0n, 9n);
const nestedResOpt2EchoSome = readCWordsRow(nested4Out, 4);
check(
  nestedResOpt2EchoSome.join(",") === "0,0,0,9",
  `nested res opt2 echo some ${nestedResOpt2EchoSome}`,
);
console.log(`wasm_nested_res_opt2_echo_some=${nestedResOpt2EchoSome.join(",")}`);
e.wasm_nested_res_opt2_echo(nested4Out, 4n, 0n, 1n, 99n);
const nestedResOpt2EchoNorm = readCWordsRow(nested4Out, 4);
check(
  nestedResOpt2EchoNorm.join(",") === "1,0,0,0",
  `nested res opt2 echo norm ${nestedResOpt2EchoNorm}`,
);
console.log(`wasm_nested_res_opt2_echo_norm=${nestedResOpt2EchoNorm.join(",")}`);

e.wasm_nested_opt_res_ok(nested4Out);
const nestedOptResOk = readCWordsRow(nested4Out, 4);
check(nestedOptResOk.join(",") === "0,0,0,9", `nested opt res ok ${nestedOptResOk}`);
console.log(`wasm_nested_opt_res_ok=${nestedOptResOk.join(",")}`);
e.wasm_nested_opt_res_err(nested4Out);
const nestedOptResErr = readCWordsRow(nested4Out, 4);
check(nestedOptResErr.join(",") === "0,1,-4,0", `nested opt res err ${nestedOptResErr}`);
console.log(`wasm_nested_opt_res_err=${nestedOptResErr.join(",")}`);
e.wasm_nested_opt_res_none(nested4Out);
const nestedOptResNone = readCWordsRow(nested4Out, 4);
check(nestedOptResNone.join(",") === "1,0,0,0", `nested opt res none ${nestedOptResNone}`);
console.log(`wasm_nested_opt_res_none=${nestedOptResNone.join(",")}`);
e.wasm_nested_opt_res_echo(nested4Out, 0n, 0n, 1n, 99n);
const nestedOptResEchoNoneInner = readCWordsRow(nested4Out, 4);
check(
  nestedOptResEchoNoneInner.join(",") === "0,0,1,0",
  `nested opt res echo none inner ${nestedOptResEchoNoneInner}`,
);
console.log(`wasm_nested_opt_res_echo_none_inner=${nestedOptResEchoNoneInner.join(",")}`);
e.wasm_nested_opt_res_echo(nested4Out, 0n, 7n, -3n, 99n);
const nestedOptResEchoErr = readCWordsRow(nested4Out, 4);
check(
  nestedOptResEchoErr.join(",") === "0,1,-3,0",
  `nested opt res echo err ${nestedOptResEchoErr}`,
);
console.log(`wasm_nested_opt_res_echo_err=${nestedOptResEchoErr.join(",")}`);

const nested5Out = e.octo_alloc(40n);
e.wasm_nested_opt_over_res_ok(nested5Out);
const nestedOptOverResOk = readCWordsRow(nested5Out, 5);
check(
  nestedOptOverResOk.join(",") === "0,0,0,0,8",
  `nested opt over res ok ${nestedOptOverResOk}`,
);
console.log(`wasm_nested_opt_over_res_ok=${nestedOptOverResOk.join(",")}`);
e.wasm_nested_opt_over_res_none(nested5Out);
const nestedOptOverResNone = readCWordsRow(nested5Out, 5);
check(
  nestedOptOverResNone.join(",") === "1,0,0,0,0",
  `nested opt over res none ${nestedOptOverResNone}`,
);
console.log(`wasm_nested_opt_over_res_none=${nestedOptOverResNone.join(",")}`);
e.wasm_nested_opt_over_res_echo(nested5Out, 0n, 1n, -2n, 99n, 99n);
const nestedOptOverResEchoErr = readCWordsRow(nested5Out, 5);
check(
  nestedOptOverResEchoErr.join(",") === "0,1,-2,0,0",
  `nested opt over res echo err ${nestedOptOverResEchoErr}`,
);
console.log(`wasm_nested_opt_over_res_echo_err=${nestedOptOverResEchoErr.join(",")}`);
e.wasm_nested_opt_over_res_echo(nested5Out, 9n, 9n, 9n, 9n, 9n);
const nestedOptOverResEchoNone = readCWordsRow(nested5Out, 5);
check(
  nestedOptOverResEchoNone.join(",") === "1,0,0,0,0",
  `nested opt over res echo none ${nestedOptOverResEchoNone}`,
);
console.log(`wasm_nested_opt_over_res_echo_none=${nestedOptOverResEchoNone.join(",")}`);
e.octo_free(nested5Out);

e.wasm_nested_res_res_okerr(nested4Out);
const nestedResResOkerr = readCWordsRow(nested4Out, 4);
check(nestedResResOkerr.join(",") === "0,1,1,0", `nested res res okerr ${nestedResResOkerr}`);
console.log(`wasm_nested_res_res_okerr=${nestedResResOkerr.join(",")}`);
e.wasm_nested_res_res_echo(nested4Out, 1n, 0n, 0n, 4n);
const nestedResResEchoErr = readCWordsRow(nested4Out, 4);
check(nestedResResEchoErr.join(",") === "1,0,0,4", `nested res res echo err ${nestedResResEchoErr}`);
console.log(`wasm_nested_res_res_echo_err=${nestedResResEchoErr.join(",")}`);
e.wasm_nested_res_res_echo(nested4Out, 0n, 0n, 3n, 99n);
const nestedResResEchoOk = readCWordsRow(nested4Out, 4);
check(nestedResResEchoOk.join(",") === "0,0,3,0", `nested res res echo ok ${nestedResResEchoOk}`);
console.log(`wasm_nested_res_res_echo_ok=${nestedResResEchoOk.join(",")}`);

e.wasm_nested_opt2_result_some(nested4Out);
const nestedOpt2ResultSome = readCWordsRow(nested4Out, 4);
check(nestedOpt2ResultSome.join(",") === "0,0,0,7", `nested opt2 result some ${nestedOpt2ResultSome}`);
console.log(`wasm_nested_opt2_result_some=${nestedOpt2ResultSome.join(",")}`);
e.wasm_nested_opt2_result_some_err(nested4Out);
const nestedOpt2ResultSomeErr = readCWordsRow(nested4Out, 4);
check(
  nestedOpt2ResultSomeErr.join(",") === "0,0,1,1",
  `nested opt2 result some err ${nestedOpt2ResultSomeErr}`,
);
console.log(`wasm_nested_opt2_result_some_err=${nestedOpt2ResultSomeErr.join(",")}`);
e.wasm_nested_opt2_result_echo(nested4Out, 0n, 1n, 9n, 9n);
const nestedOpt2ResultEchoInnerNone = readCWordsRow(nested4Out, 4);
check(
  nestedOpt2ResultEchoInnerNone.join(",") === "0,1,0,0",
  `nested opt2 result echo inner none ${nestedOpt2ResultEchoInnerNone}`,
);
console.log(`wasm_nested_opt2_result_echo_inner_none=${nestedOpt2ResultEchoInnerNone.join(",")}`);
e.wasm_nested_opt2_result_echo(nested4Out, 5n, 0n, 0n, 2n);
const nestedOpt2ResultEchoNone = readCWordsRow(nested4Out, 4);
check(
  nestedOpt2ResultEchoNone.join(",") === "1,0,0,0",
  `nested opt2 result echo none ${nestedOpt2ResultEchoNone}`,
);
console.log(`wasm_nested_opt2_result_echo_none=${nestedOpt2ResultEchoNone.join(",")}`);

e.wasm_nested_bool_ok(nested4Out);
const nestedBoolOk = readCWordsRow(nested4Out, 4);
check(nestedBoolOk.join(",") === "0,0,0,1", `nested bool ok ${nestedBoolOk}`);
console.log(`wasm_nested_bool_ok=${nestedBoolOk.join(",")}`);
e.wasm_nested_bool_err(nested4Out);
const nestedBoolErr = readCWordsRow(nested4Out, 4);
check(nestedBoolErr.join(",") === "1,1,0,0", `nested bool err ${nestedBoolErr}`);
console.log(`wasm_nested_bool_err=${nestedBoolErr.join(",")}`);
e.wasm_nested_bool_echo(nested4Out, 0n, 0n, 1n, 99n);
const nestedBoolEchoNoneInner = readCWordsRow(nested4Out, 4);
check(
  nestedBoolEchoNoneInner.join(",") === "0,0,1,0",
  `nested bool echo none inner ${nestedBoolEchoNoneInner}`,
);
console.log(`wasm_nested_bool_echo_none_inner=${nestedBoolEchoNoneInner.join(",")}`);
e.wasm_nested_bool_echo(nested4Out, 1n, 0n, 9n, 9n);
const nestedBoolEchoErrFalse = readCWordsRow(nested4Out, 4);
check(
  nestedBoolEchoErrFalse.join(",") === "1,0,0,0",
  `nested bool echo err false ${nestedBoolEchoErrFalse}`,
);
console.log(`wasm_nested_bool_echo_err_false=${nestedBoolEchoErrFalse.join(",")}`);
e.octo_free(nested4Out);

const nestedRowsOut = e.octo_alloc(16n);
const nestedRowsEchoInput = e.octo_alloc(96n);
const nestedRowsEchoRaw = [
  [0, 0, 0, 5],
  [0, 0, 1, 99],
  [1, -7, 99, 99],
];
for (const [index, row] of nestedRowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(Number(nestedRowsEchoInput) + index * 32 + word * 8, BigInt(value), true);
  }
}
e.wasm_nested_res_opt2_rows_echo(nestedRowsOut, nestedRowsEchoInput, 3n);
const nestedResOpt2RowsEcho = readCList(nestedRowsOut);
const nestedResOpt2RowsEchoRendered = readCWordsRowList(nestedResOpt2RowsEcho, 4);
check(
  nestedResOpt2RowsEchoRendered === "3:[0,0,0,5];[0,0,1,0];[1,-7,0,0]",
  `nested res opt2 rows echo ${nestedResOpt2RowsEchoRendered}`,
);
console.log(`wasm_nested_res_opt2_rows_echo=${nestedResOpt2RowsEchoRendered}`);
if (nestedResOpt2RowsEcho.ptr) e.octo_free(nestedResOpt2RowsEcho.ptr);

e.wasm_nested_res_opt2_rows_make(nestedRowsOut);
const nestedResOpt2RowsMake = readCList(nestedRowsOut);
const nestedResOpt2RowsMakeRendered = readCWordsRowList(nestedResOpt2RowsMake, 4);
check(
  nestedResOpt2RowsMakeRendered === "3:[0,0,0,1];[0,1,0,0];[1,-5,0,0]",
  `nested res opt2 rows make ${nestedResOpt2RowsMakeRendered}`,
);
console.log(`wasm_nested_res_opt2_rows_make=${nestedResOpt2RowsMakeRendered}`);
if (nestedResOpt2RowsMake.ptr) e.octo_free(nestedResOpt2RowsMake.ptr);

const nestedOptRowsEchoInput = e.octo_alloc(96n);
const nestedOptRowsEchoRaw = [
  [0, 0, 0, 2],
  [0, 1, -6, 99],
  [7, 9, 9, 9],
];
for (const [index, row] of nestedOptRowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(
      Number(nestedOptRowsEchoInput) + index * 32 + word * 8,
      BigInt(value),
      true,
    );
  }
}
e.wasm_nested_opt_res_rows_echo(nestedRowsOut, nestedOptRowsEchoInput, 3n);
const nestedOptResRowsEcho = readCList(nestedRowsOut);
const nestedOptResRowsEchoRendered = readCWordsRowList(nestedOptResRowsEcho, 4);
check(
  nestedOptResRowsEchoRendered === "3:[0,0,0,2];[0,1,-6,0];[1,0,0,0]",
  `nested opt res rows echo ${nestedOptResRowsEchoRendered}`,
);
console.log(`wasm_nested_opt_res_rows_echo=${nestedOptResRowsEchoRendered}`);
if (nestedOptResRowsEcho.ptr) e.octo_free(nestedOptResRowsEcho.ptr);

e.wasm_nested_opt_res_rows_make(nestedRowsOut);
const nestedOptResRowsMake = readCList(nestedRowsOut);
const nestedOptResRowsMakeRendered = readCWordsRowList(nestedOptResRowsMake, 4);
check(
  nestedOptResRowsMakeRendered === "3:[0,0,0,2];[0,1,-6,0];[1,0,0,0]",
  `nested opt res rows make ${nestedOptResRowsMakeRendered}`,
);
console.log(`wasm_nested_opt_res_rows_make=${nestedOptResRowsMakeRendered}`);
if (nestedOptResRowsMake.ptr) e.octo_free(nestedOptResRowsMake.ptr);

const nested5RowsEchoInput = e.octo_alloc(120n);
const nested5RowsEchoRaw = [
  [0, 0, 0, 0, 8],
  [0, 1, -2, 99, 99],
  [9, 9, 9, 9, 9],
];
for (const [index, row] of nested5RowsEchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(
      Number(nested5RowsEchoInput) + index * 40 + word * 8,
      BigInt(value),
      true,
    );
  }
}
e.wasm_nested_opt_over_res_rows_echo(nestedRowsOut, nested5RowsEchoInput, 3n);
const nestedOptOverResRowsEcho = readCList(nestedRowsOut);
const nestedOptOverResRowsEchoRendered = readCWordsRowList(nestedOptOverResRowsEcho, 5);
check(
  nestedOptOverResRowsEchoRendered === "3:[0,0,0,0,8];[0,1,-2,0,0];[1,0,0,0,0]",
  `nested opt over res rows echo ${nestedOptOverResRowsEchoRendered}`,
);
console.log(`wasm_nested_opt_over_res_rows_echo=${nestedOptOverResRowsEchoRendered}`);
if (nestedOptOverResRowsEcho.ptr) e.octo_free(nestedOptOverResRowsEcho.ptr);

e.wasm_nested_opt_over_res_rows_make(nestedRowsOut);
const nestedOptOverResRowsMake = readCList(nestedRowsOut);
const nestedOptOverResRowsMakeRendered = readCWordsRowList(nestedOptOverResRowsMake, 5);
check(
  nestedOptOverResRowsMakeRendered === "3:[0,0,0,0,3];[0,1,4,0,0];[1,0,0,0,0]",
  `nested opt over res rows make ${nestedOptOverResRowsMakeRendered}`,
);
console.log(`wasm_nested_opt_over_res_rows_make=${nestedOptOverResRowsMakeRendered}`);
if (nestedOptOverResRowsMake.ptr) e.octo_free(nestedOptOverResRowsMake.ptr);

const nestedOpt2EchoInput = e.octo_alloc(128n);
const nestedOpt2EchoRaw = [
  [0, 0, 0, 5],
  [0, 0, 1, 1],
  [0, 1, 0, 0],
  [1, 0, 0, 0],
];
for (const [index, row] of nestedOpt2EchoRaw.entries()) {
  for (const [word, value] of row.entries()) {
    dv().setBigInt64(
      Number(nestedOpt2EchoInput) + index * 32 + word * 8,
      BigInt(value),
      true,
    );
  }
}
e.wasm_nested_opt2_result_rows_echo(nestedRowsOut, nestedOpt2EchoInput, 4n);
const nestedOpt2ResultRowsEcho = readCList(nestedRowsOut);
const nestedOpt2ResultRowsEchoRendered = readCWordsRowList(nestedOpt2ResultRowsEcho, 4);
check(
  nestedOpt2ResultRowsEchoRendered === "4:[0,0,0,5];[0,0,1,1];[0,1,0,0];[1,0,0,0]",
  `nested opt2 result rows echo ${nestedOpt2ResultRowsEchoRendered}`,
);
console.log(`wasm_nested_opt2_result_rows_echo=${nestedOpt2ResultRowsEchoRendered}`);
if (nestedOpt2ResultRowsEcho.ptr) e.octo_free(nestedOpt2ResultRowsEcho.ptr);

e.wasm_nested_opt2_result_rows_make(nestedRowsOut);
const nestedOpt2ResultRowsMake = readCList(nestedRowsOut);
const nestedOpt2ResultRowsMakeRendered = readCWordsRowList(nestedOpt2ResultRowsMake, 4);
check(
  nestedOpt2ResultRowsMakeRendered === "4:[0,0,0,5];[0,0,1,1];[0,1,0,0];[1,0,0,0]",
  `nested opt2 result rows make ${nestedOpt2ResultRowsMakeRendered}`,
);
console.log(`wasm_nested_opt2_result_rows_make=${nestedOpt2ResultRowsMakeRendered}`);
if (nestedOpt2ResultRowsMake.ptr) e.octo_free(nestedOpt2ResultRowsMake.ptr);
e.octo_free(nestedRowsOut);

// C ABI affine user struct values and list rows (D426).
const recEchoOut = e.octo_alloc(24n);
const recEchoName = allocString("hi");
e.wasm_rec_echo(
  recEchoOut,
  3n,
  BigInt(recEchoName.ptr),
  BigInt(recEchoName.len),
);
const recEcho = readCStructAffineRec(recEchoOut);
check(showRec(recEcho) === "3:hi", `rec echo ${showRec(recEcho)}`);
console.log(`wasm_rec_echo=${showRec(recEcho)}`);
freeRec(recEcho);
e.octo_free(recEchoOut);

const recMakeOut = e.octo_alloc(24n);
e.wasm_rec_make(recMakeOut);
const recMake = readCStructAffineRec(recMakeOut);
check(showRec(recMake) === "5:abc", `rec make ${showRec(recMake)}`);
console.log(`wasm_rec_make=${showRec(recMake)}`);
freeRec(recMake);
e.octo_free(recMakeOut);

const recLitOut = e.octo_alloc(24n);
e.wasm_rec_lit(recLitOut);
const recLit = readCStructAffineRec(recLitOut);
check(showRec(recLit) === "7:lit", `rec lit ${showRec(recLit)}`);
console.log(`wasm_rec_lit=${showRec(recLit)}`);
freeRec(recLit);
e.octo_free(recLitOut);

const recLenName = allocString("abcd");
const recLen = e.wasm_rec_len(4n, BigInt(recLenName.ptr), BigInt(recLenName.len));
check(recLen === 8n, `rec len ${recLen}`);
console.log(`wasm_rec_len=${recLen}`);

const recRowsEchoOut = e.octo_alloc(16n);
const recRowsEchoInput = allocRecRows([
  [1, "ab"],
  [2, "lit"],
]);
e.wasm_rec_rows_echo(
  recRowsEchoOut,
  recRowsEchoInput.ptr,
  BigInt(recRowsEchoInput.len),
);
const recRowsEchoList = readCList(recRowsEchoOut);
const recRowsEcho = readRecRows(recRowsEchoList);
const recRowsEchoText = recRowsEcho.map(showRec).join(";");
check(recRowsEchoText === "1:ab;2:lit", `rec rows echo ${recRowsEchoText}`);
console.log(`wasm_rec_rows_echo=${recRowsEchoText}`);
freeRecRows(recRowsEcho);
if (recRowsEchoList.ptr) e.octo_free(recRowsEchoList.ptr);
e.octo_free(recRowsEchoOut);

const recRowsMakeOut = e.octo_alloc(16n);
e.wasm_rec_rows_make(recRowsMakeOut);
const recRowsMakeList = readCList(recRowsMakeOut);
const recRowsMake = readRecRows(recRowsMakeList);
const recRowsMakeText = recRowsMake.map(showRec).join(";");
check(recRowsMakeText === "1:ab;2:lit", `rec rows make ${recRowsMakeText}`);
console.log(`wasm_rec_rows_make=${recRowsMakeText}`);
freeRecRows(recRowsMake);
if (recRowsMakeList.ptr) e.octo_free(recRowsMakeList.ptr);
e.octo_free(recRowsMakeOut);

const recRowsSumInput = allocRecRows([
  [1, "ab"],
  [2, "abc"],
]);
const recRowsSum = e.wasm_rec_rows_sum(
  recRowsSumInput.ptr,
  BigInt(recRowsSumInput.len),
);
check(recRowsSum === 8n, `rec rows sum ${recRowsSum}`);
console.log(`wasm_rec_rows_sum=${recRowsSum}`);

// C ABI affine user struct Option/Result values and list rows (D427).
const recOptEchoOut = e.octo_alloc(32n);
const recOptEchoName = allocString("hi");
e.wasm_rec_opt_echo(
  recOptEchoOut,
  0n,
  3n,
  BigInt(recOptEchoName.ptr),
  BigInt(recOptEchoName.len),
);
const recOptEcho = readCOptRec(recOptEchoOut);
check(showOptRec(recOptEcho) === "some:3:hi", `rec opt echo ${showOptRec(recOptEcho)}`);
console.log(`wasm_rec_opt_echo=${showOptRec(recOptEcho)}`);
freeOptRec(recOptEcho);
e.octo_free(recOptEchoOut);

const recOptEchoNoneOut = e.octo_alloc(32n);
e.wasm_rec_opt_echo(recOptEchoNoneOut, 1n, 0n, 0n, 0n);
const recOptEchoNone = readCOptRec(recOptEchoNoneOut);
check(recOptEchoNone.tag === 1, `rec opt echo none ${recOptEchoNone.tag}`);
console.log(`wasm_rec_opt_echo_none=${showOptRec(recOptEchoNone)}`);
e.octo_free(recOptEchoNoneOut);

const recOptMakeOut = e.octo_alloc(32n);
const recOptMakeName = allocString("ok");
e.wasm_rec_opt_make(
  recOptMakeOut,
  5n,
  recOptMakeName.ptr,
  BigInt(recOptMakeName.len),
);
e.octo_free(recOptMakeName.ptr);
const recOptMake = readCOptRec(recOptMakeOut);
check(showOptRec(recOptMake) === "some:5:ok", `rec opt make ${showOptRec(recOptMake)}`);
console.log(`wasm_rec_opt_make=${showOptRec(recOptMake)}`);
freeOptRec(recOptMake);
e.octo_free(recOptMakeOut);

const recOptNoneOut = e.octo_alloc(32n);
e.wasm_rec_opt_none(recOptNoneOut);
const recOptNone = readCOptRec(recOptNoneOut);
check(recOptNone.tag === 1, `rec opt none ${recOptNone.tag}`);
console.log(`wasm_rec_opt_none=${showOptRec(recOptNone)}`);
e.octo_free(recOptNoneOut);

const recResEchoOkOut = e.octo_alloc(32n);
const recResEchoOkName = allocString("ab");
e.wasm_rec_res_echo(
  recResEchoOkOut,
  0n,
  2n,
  BigInt(recResEchoOkName.ptr),
  BigInt(recResEchoOkName.len),
);
const recResEchoOk = readCResultRec(recResEchoOkOut);
check(showResRec(recResEchoOk) === "ok:2:ab", `rec res echo ok ${showResRec(recResEchoOk)}`);
console.log(`wasm_rec_res_echo_ok=${showResRec(recResEchoOk)}`);
freeResRec(recResEchoOk);
e.octo_free(recResEchoOkOut);

const recResEchoErrOut = e.octo_alloc(32n);
const recResEchoErrName = allocString("cd");
e.wasm_rec_res_echo(
  recResEchoErrOut,
  1n,
  4n,
  BigInt(recResEchoErrName.ptr),
  BigInt(recResEchoErrName.len),
);
const recResEchoErr = readCResultRec(recResEchoErrOut);
check(showResRec(recResEchoErr) === "err:4:cd", `rec res echo err ${showResRec(recResEchoErr)}`);
console.log(`wasm_rec_res_echo_err=${showResRec(recResEchoErr)}`);
freeResRec(recResEchoErr);
e.octo_free(recResEchoErrOut);

const recResMakeOkOut = e.octo_alloc(32n);
const recResMakeOkName = allocString("rm");
e.wasm_rec_res_make(
  recResMakeOkOut,
  1,
  6n,
  recResMakeOkName.ptr,
  BigInt(recResMakeOkName.len),
);
e.octo_free(recResMakeOkName.ptr);
const recResMakeOk = readCResultRec(recResMakeOkOut);
check(showResRec(recResMakeOk) === "ok:6:rm", `rec res make ok ${showResRec(recResMakeOk)}`);
console.log(`wasm_rec_res_make_ok=${showResRec(recResMakeOk)}`);
freeResRec(recResMakeOk);
e.octo_free(recResMakeOkOut);

const recResMakeErrOut = e.octo_alloc(32n);
const recResMakeErrName = allocString("re");
e.wasm_rec_res_make(
  recResMakeErrOut,
  0,
  7n,
  recResMakeErrName.ptr,
  BigInt(recResMakeErrName.len),
);
e.octo_free(recResMakeErrName.ptr);
const recResMakeErr = readCResultRec(recResMakeErrOut);
check(showResRec(recResMakeErr) === "err:8:re", `rec res make err ${showResRec(recResMakeErr)}`);
console.log(`wasm_rec_res_make_err=${showResRec(recResMakeErr)}`);
freeResRec(recResMakeErr);
e.octo_free(recResMakeErrOut);

const recOptRowsEchoOut = e.octo_alloc(16n);
const recOptRowsEchoInput = allocOptRecRows([
  [0, 1, "ab"],
  [1, 0, ""],
  [0, 2, "lit"],
]);
e.wasm_rec_opt_rows_echo(
  recOptRowsEchoOut,
  recOptRowsEchoInput.ptr,
  BigInt(recOptRowsEchoInput.len),
);
const recOptRowsEchoList = readCList(recOptRowsEchoOut);
const recOptRowsEcho = readOptRecRows(recOptRowsEchoList);
const recOptRowsEchoText = recOptRowsEcho.map(showOptRec).join(";");
check(recOptRowsEchoText === "some:1:ab;none;some:2:lit", `rec opt rows echo ${recOptRowsEchoText}`);
console.log(`wasm_rec_opt_rows_echo=${recOptRowsEchoText}`);
freeOptRecRows(recOptRowsEcho);
if (recOptRowsEchoList.ptr) e.octo_free(recOptRowsEchoList.ptr);
e.octo_free(recOptRowsEchoOut);

const recOptRowsMakeOut = e.octo_alloc(16n);
e.wasm_rec_opt_rows_make(recOptRowsMakeOut);
const recOptRowsMakeList = readCList(recOptRowsMakeOut);
const recOptRowsMake = readOptRecRows(recOptRowsMakeList);
const recOptRowsMakeText = recOptRowsMake.map(showOptRec).join(";");
check(recOptRowsMakeText === "some:1:ab;none;some:2:lit", `rec opt rows make ${recOptRowsMakeText}`);
console.log(`wasm_rec_opt_rows_make=${recOptRowsMakeText}`);
freeOptRecRows(recOptRowsMake);
if (recOptRowsMakeList.ptr) e.octo_free(recOptRowsMakeList.ptr);
e.octo_free(recOptRowsMakeOut);

const recResRowsEchoOut = e.octo_alloc(16n);
const recResRowsEchoInput = allocResRecRows([
  [0, 3, "c"],
  [1, 4, "d"],
]);
e.wasm_rec_res_rows_echo(
  recResRowsEchoOut,
  recResRowsEchoInput.ptr,
  BigInt(recResRowsEchoInput.len),
);
const recResRowsEchoList = readCList(recResRowsEchoOut);
const recResRowsEcho = readResRecRows(recResRowsEchoList);
const recResRowsEchoText = recResRowsEcho.map(showResRec).join(";");
check(recResRowsEchoText === "ok:3:c;err:4:d", `rec res rows echo ${recResRowsEchoText}`);
console.log(`wasm_rec_res_rows_echo=${recResRowsEchoText}`);
freeResRecRows(recResRowsEcho);
if (recResRowsEchoList.ptr) e.octo_free(recResRowsEchoList.ptr);
e.octo_free(recResRowsEchoOut);

const recResRowsMakeOut = e.octo_alloc(16n);
e.wasm_rec_res_rows_make(recResRowsMakeOut);
const recResRowsMakeList = readCList(recResRowsMakeOut);
const recResRowsMake = readResRecRows(recResRowsMakeList);
const recResRowsMakeText = recResRowsMake.map(showResRec).join(";");
check(recResRowsMakeText === "ok:4:xy;err:5:lit", `rec res rows make ${recResRowsMakeText}`);
console.log(`wasm_rec_res_rows_make=${recResRowsMakeText}`);
freeResRecRows(recResRowsMake);
if (recResRowsMakeList.ptr) e.octo_free(recResRowsMakeList.ptr);
e.octo_free(recResRowsMakeOut);

// C ABI affine structural tuple values and list rows (D428).
function readCTupPair(out, base = out) {
  const view = new DataView(e.memory.buffer);
  const a = Number(view.getBigInt64(base, true));
  const ptr = Number(view.getBigInt64(base + 8, true));
  const len = Number(view.getBigInt64(base + 16, true));
  const text = len === 0 ? "" : decoder.decode(new Uint8Array(e.memory.buffer, ptr, len));
  return { a, ptr, len, text };
}
function showTupPair(row) {
  return `${row.a}:${row.text}`;
}
function allocTupRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 24));
  rows.forEach((row, index) => {
    const s = allocString(row[1]);
    const base = ptr + index * 24;
    const view = new DataView(e.memory.buffer);
    view.setBigInt64(base, BigInt(row[0]), true);
    view.setBigInt64(base + 8, BigInt(s.ptr), true);
    view.setBigInt64(base + 16, BigInt(s.len), true);
  });
  return { ptr, len: rows.length };
}
function readTupRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(readCTupPair(list.ptr + index * 24));
  }
  return rows;
}
function readTupOptRow(out) {
  const view = new DataView(e.memory.buffer);
  const tag = Number(view.getBigInt64(out, true));
  if (tag !== 0) return { tag: 1, a: 0, ptr: 0, len: 0, text: "" };
  const row = readCTupPair(out, out + 8);
  return { tag: 0, ...row };
}
function showTupOpt(row) {
  return row.tag === 0 ? `some:${row.a}:${row.text}` : "none";
}
function allocTupOptRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 32));
  rows.forEach((row, index) => {
    const base = ptr + index * 32;
    const view = new DataView(e.memory.buffer);
    if (row === null) {
      view.setBigInt64(base, 1n, true);
      view.setBigInt64(base + 8, 0n, true);
      view.setBigInt64(base + 16, 0n, true);
      view.setBigInt64(base + 24, 0n, true);
    } else {
      const s = allocString(row[1]);
      view.setBigInt64(base, 0n, true);
      view.setBigInt64(base + 8, BigInt(row[0]), true);
      view.setBigInt64(base + 16, BigInt(s.ptr), true);
      view.setBigInt64(base + 24, BigInt(s.len), true);
    }
  });
  return { ptr, len: rows.length };
}
function readTupOptRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(readTupOptRow(list.ptr + index * 32));
  }
  return rows;
}
function readTupResRow(out) {
  const view = new DataView(e.memory.buffer);
  const tag = Number(view.getBigInt64(out, true));
  const w0 = Number(view.getBigInt64(out + 8, true));
  const ptr = Number(view.getBigInt64(out + 16, true));
  const len = Number(view.getBigInt64(out + 24, true));
  const text = len === 0 ? "" : decoder.decode(new Uint8Array(e.memory.buffer, ptr, len));
  return { tag: tag === 0 ? 0 : 1, w0, ptr, len, text };
}
function showTupRes(row) {
  return `${row.tag === 0 ? "ok" : "err"}:${row.w0}:${row.text}`;
}
function allocTupResRows(rows) {
  const ptr = e.octo_alloc(BigInt(rows.length * 32));
  rows.forEach((row, index) => {
    const s = allocString(row[2]);
    const base = ptr + index * 32;
    const view = new DataView(e.memory.buffer);
    view.setBigInt64(base, BigInt(row[0]), true);
    view.setBigInt64(base + 8, BigInt(row[1]), true);
    view.setBigInt64(base + 16, BigInt(s.ptr), true);
    view.setBigInt64(base + 24, BigInt(s.len), true);
  });
  return { ptr, len: rows.length };
}
function readTupResRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(readTupResRow(list.ptr + index * 32));
  }
  return rows;
}

const tupEchoOut = e.octo_alloc(24n);
const tupEchoName = allocString("hi");
e.wasm_tup_echo(tupEchoOut, 3n, BigInt(tupEchoName.ptr), BigInt(tupEchoName.len));
const tupEcho = readCTupPair(tupEchoOut);
check(showTupPair(tupEcho) === "3:hi", `tup echo ${showTupPair(tupEcho)}`);
console.log(`wasm_tup_echo=${showTupPair(tupEcho)}`);
e.octo_free(tupEcho.ptr);
e.octo_free(tupEchoOut);

const tupMakeOut = e.octo_alloc(24n);
const tupMakeName = allocString("mk");
e.wasm_tup_make(tupMakeOut, 5n, tupMakeName.ptr, BigInt(tupMakeName.len));
e.octo_free(tupMakeName.ptr);
const tupMake = readCTupPair(tupMakeOut);
check(showTupPair(tupMake) === "5:mk", `tup make ${showTupPair(tupMake)}`);
console.log(`wasm_tup_make=${showTupPair(tupMake)}`);
e.octo_free(tupMake.ptr);
e.octo_free(tupMakeOut);

const tupLitOut = e.octo_alloc(24n);
e.wasm_tup_lit(tupLitOut);
const tupLit = readCTupPair(tupLitOut);
check(showTupPair(tupLit) === "7:lit", `tup lit ${showTupPair(tupLit)}`);
console.log(`wasm_tup_lit=${showTupPair(tupLit)}`);
e.octo_free(tupLit.ptr);
e.octo_free(tupLitOut);

const nestedOut = e.octo_alloc(32n);
const nestedName = allocString("ns");
e.wasm_tup_nested_echo(
  nestedOut,
  1n,
  BigInt(nestedName.ptr),
  BigInt(nestedName.len),
  42n,
);
{
  const view = new DataView(e.memory.buffer);
  const flag = Number(view.getBigInt64(nestedOut, true));
  const ptr = Number(view.getBigInt64(nestedOut + 8, true));
  const len = Number(view.getBigInt64(nestedOut + 16, true));
  const tail = Number(view.getBigInt64(nestedOut + 24, true));
  const text = decoder.decode(new Uint8Array(e.memory.buffer, ptr, len));
  check(flag === 1 && text === "ns" && tail === 42, `tup nested ${flag}:${text}:${tail}`);
  console.log(`wasm_tup_nested_echo=${flag}:${text}:${tail}`);
  e.octo_free(ptr);
}
e.octo_free(nestedOut);

const tupRowsOut = e.octo_alloc(16n);
const tupRowsInput = allocTupRows([
  [1, "ab"],
  [2, "lit"],
]);
e.wasm_tup_rows_echo(tupRowsOut, tupRowsInput.ptr, BigInt(tupRowsInput.len));
const tupRowsEchoList = readCList(tupRowsOut);
const tupRowsEcho = readTupRows(tupRowsEchoList);
const tupRowsEchoText = tupRowsEcho.map(showTupPair).join(";");
check(tupRowsEchoText === "1:ab;2:lit", `tup rows echo ${tupRowsEchoText}`);
console.log(`wasm_tup_rows_echo=${tupRowsEchoText}`);
for (const row of tupRowsEcho) e.octo_free(row.ptr);
if (tupRowsEchoList.ptr) e.octo_free(tupRowsEchoList.ptr);
e.octo_free(tupRowsOut);

const tupRowsMakeOut = e.octo_alloc(16n);
e.wasm_tup_rows_make(tupRowsMakeOut);
const tupRowsMakeList = readCList(tupRowsMakeOut);
const tupRowsMake = readTupRows(tupRowsMakeList);
const tupRowsMakeText = tupRowsMake.map(showTupPair).join(";");
check(tupRowsMakeText === "1:ab;2:lit", `tup rows make ${tupRowsMakeText}`);
console.log(`wasm_tup_rows_make=${tupRowsMakeText}`);
for (const row of tupRowsMake) e.octo_free(row.ptr);
if (tupRowsMakeList.ptr) e.octo_free(tupRowsMakeList.ptr);
e.octo_free(tupRowsMakeOut);

const tupSumInput = allocTupRows([
  [1, "ab"],
  [2, "abc"],
]);
const tupSum = e.wasm_tup_sum(tupSumInput.ptr, BigInt(tupSumInput.len));
check(tupSum === 8n, `tup sum ${tupSum}`);
console.log(`wasm_tup_sum=${tupSum}`);

const tupOptEchoOut = e.octo_alloc(32n);
const tupOptEchoName = allocString("hi");
e.wasm_tup_opt_echo(
  tupOptEchoOut,
  0n,
  3n,
  BigInt(tupOptEchoName.ptr),
  BigInt(tupOptEchoName.len),
);
const tupOptEcho = readTupOptRow(tupOptEchoOut);
check(showTupOpt(tupOptEcho) === "some:3:hi", `tup opt echo ${showTupOpt(tupOptEcho)}`);
console.log(`wasm_tup_opt_echo=${showTupOpt(tupOptEcho)}`);
e.octo_free(tupOptEcho.ptr);
e.octo_free(tupOptEchoOut);

const tupOptEchoNoneOut = e.octo_alloc(32n);
e.wasm_tup_opt_echo(tupOptEchoNoneOut, 1n, 0n, 0n, 0n);
const tupOptEchoNone = readTupOptRow(tupOptEchoNoneOut);
check(tupOptEchoNone.tag === 1, `tup opt echo none ${tupOptEchoNone.tag}`);
console.log(`wasm_tup_opt_echo_none=${showTupOpt(tupOptEchoNone)}`);
e.octo_free(tupOptEchoNoneOut);

const tupOptMakeOut = e.octo_alloc(32n);
const tupOptMakeName = allocString("ok");
e.wasm_tup_opt_make(
  tupOptMakeOut,
  5n,
  tupOptMakeName.ptr,
  BigInt(tupOptMakeName.len),
);
e.octo_free(tupOptMakeName.ptr);
const tupOptMake = readTupOptRow(tupOptMakeOut);
check(showTupOpt(tupOptMake) === "some:5:ok", `tup opt make ${showTupOpt(tupOptMake)}`);
console.log(`wasm_tup_opt_make=${showTupOpt(tupOptMake)}`);
e.octo_free(tupOptMake.ptr);
e.octo_free(tupOptMakeOut);

const tupOptLitOut = e.octo_alloc(32n);
e.wasm_tup_opt_lit(tupOptLitOut);
const tupOptLit = readTupOptRow(tupOptLitOut);
check(showTupOpt(tupOptLit) === "some:4:lit", `tup opt lit ${showTupOpt(tupOptLit)}`);
console.log(`wasm_tup_opt_lit=${showTupOpt(tupOptLit)}`);
e.octo_free(tupOptLit.ptr);
e.octo_free(tupOptLitOut);

const tupOptRowsOut = e.octo_alloc(16n);
const tupOptRowsInput = allocTupOptRows([
  [1, "ab"],
  null,
  [2, "lit"],
]);
e.wasm_tup_opt_rows_echo(
  tupOptRowsOut,
  tupOptRowsInput.ptr,
  BigInt(tupOptRowsInput.len),
);
const tupOptRowsEchoList = readCList(tupOptRowsOut);
const tupOptRowsEcho = readTupOptRows(tupOptRowsEchoList);
const tupOptRowsEchoText = tupOptRowsEcho.map(showTupOpt).join(";");
check(tupOptRowsEchoText === "some:1:ab;none;some:2:lit", `tup opt rows echo ${tupOptRowsEchoText}`);
console.log(`wasm_tup_opt_rows_echo=${tupOptRowsEchoText}`);
for (const row of tupOptRowsEcho) if (row.ptr) e.octo_free(row.ptr);
if (tupOptRowsEchoList.ptr) e.octo_free(tupOptRowsEchoList.ptr);
e.octo_free(tupOptRowsOut);

const tupOptRowsMakeOut = e.octo_alloc(16n);
e.wasm_tup_opt_rows_make(tupOptRowsMakeOut);
const tupOptRowsMakeList = readCList(tupOptRowsMakeOut);
const tupOptRowsMake = readTupOptRows(tupOptRowsMakeList);
const tupOptRowsMakeText = tupOptRowsMake.map(showTupOpt).join(";");
check(tupOptRowsMakeText === "some:1:ab;none;some:2:lit", `tup opt rows make ${tupOptRowsMakeText}`);
console.log(`wasm_tup_opt_rows_make=${tupOptRowsMakeText}`);
for (const row of tupOptRowsMake) if (row.ptr) e.octo_free(row.ptr);
if (tupOptRowsMakeList.ptr) e.octo_free(tupOptRowsMakeList.ptr);
e.octo_free(tupOptRowsMakeOut);

const tupResEchoOkOut = e.octo_alloc(32n);
const tupResEchoOkName = allocString("ab");
e.wasm_tup_res_echo(
  tupResEchoOkOut,
  0n,
  2n,
  BigInt(tupResEchoOkName.ptr),
  BigInt(tupResEchoOkName.len),
);
const tupResEchoOk = readTupResRow(tupResEchoOkOut);
check(showTupRes(tupResEchoOk) === "ok:2:ab", `tup res echo ok ${showTupRes(tupResEchoOk)}`);
console.log(`wasm_tup_res_echo_ok=${showTupRes(tupResEchoOk)}`);
e.octo_free(tupResEchoOk.ptr);
e.octo_free(tupResEchoOkOut);

const tupResEchoErrOut = e.octo_alloc(32n);
const tupResEchoErrName = allocString("cd");
e.wasm_tup_res_echo(
  tupResEchoErrOut,
  1n,
  1n,
  BigInt(tupResEchoErrName.ptr),
  BigInt(tupResEchoErrName.len),
);
const tupResEchoErr = readTupResRow(tupResEchoErrOut);
check(showTupRes(tupResEchoErr) === "err:1:cd", `tup res echo err ${showTupRes(tupResEchoErr)}`);
console.log(`wasm_tup_res_echo_err=${showTupRes(tupResEchoErr)}`);
e.octo_free(tupResEchoErr.ptr);
e.octo_free(tupResEchoErrOut);

const tupResMakeOkOut = e.octo_alloc(32n);
const tupResMakeOkName = allocString("rm");
e.wasm_tup_res_make(
  tupResMakeOkOut,
  1,
  6n,
  tupResMakeOkName.ptr,
  BigInt(tupResMakeOkName.len),
);
e.octo_free(tupResMakeOkName.ptr);
const tupResMakeOk = readTupResRow(tupResMakeOkOut);
check(showTupRes(tupResMakeOk) === "ok:6:rm", `tup res make ok ${showTupRes(tupResMakeOk)}`);
console.log(`wasm_tup_res_make_ok=${showTupRes(tupResMakeOk)}`);
e.octo_free(tupResMakeOk.ptr);
e.octo_free(tupResMakeOkOut);

const tupResMakeErrOut = e.octo_alloc(32n);
const tupResMakeErrName = allocString("re");
e.wasm_tup_res_make(
  tupResMakeErrOut,
  0,
  7n,
  tupResMakeErrName.ptr,
  BigInt(tupResMakeErrName.len),
);
e.octo_free(tupResMakeErrName.ptr);
const tupResMakeErr = readTupResRow(tupResMakeErrOut);
check(showTupRes(tupResMakeErr) === "err:1:re", `tup res make err ${showTupRes(tupResMakeErr)}`);
console.log(`wasm_tup_res_make_err=${showTupRes(tupResMakeErr)}`);
e.octo_free(tupResMakeErr.ptr);
e.octo_free(tupResMakeErrOut);

const tupResRowsOut = e.octo_alloc(16n);
const tupResRowsInput = allocTupResRows([
  [0, 3, "c"],
  [1, 0, "d"],
]);
e.wasm_tup_res_rows_echo(
  tupResRowsOut,
  tupResRowsInput.ptr,
  BigInt(tupResRowsInput.len),
);
const tupResRowsEchoList = readCList(tupResRowsOut);
const tupResRowsEcho = readTupResRows(tupResRowsEchoList);
const tupResRowsEchoText = tupResRowsEcho.map(showTupRes).join(";");
check(tupResRowsEchoText === "ok:3:c;err:0:d", `tup res rows echo ${tupResRowsEchoText}`);
console.log(`wasm_tup_res_rows_echo=${tupResRowsEchoText}`);
for (const row of tupResRowsEcho) e.octo_free(row.ptr);
if (tupResRowsEchoList.ptr) e.octo_free(tupResRowsEchoList.ptr);
e.octo_free(tupResRowsOut);

const tupResRowsMakeOut = e.octo_alloc(16n);
e.wasm_tup_res_rows_make(tupResRowsMakeOut);
const tupResRowsMakeList = readCList(tupResRowsMakeOut);
const tupResRowsMake = readTupResRows(tupResRowsMakeList);
const tupResRowsMakeText = tupResRowsMake.map(showTupRes).join(";");
check(tupResRowsMakeText === "ok:3:cd;err:0:ef;ok:4:lit", `tup res rows make ${tupResRowsMakeText}`);
console.log(`wasm_tup_res_rows_make=${tupResRowsMakeText}`);
for (const row of tupResRowsMake) e.octo_free(row.ptr);
if (tupResRowsMakeList.ptr) e.octo_free(tupResRowsMakeList.ptr);
e.octo_free(tupResRowsMakeOut);

// C ABI affine user enum Option/Result payloads and list rows (D429).
function readCOptPayload(out) {
  const view = new DataView(e.memory.buffer);
  const slot = Number(view.getBigInt64(out, true));
  if (slot !== 0) return { slot: 1, inner: 0, payload: 0, len: 0, text: "" };
  const inner = Number(view.getBigInt64(out + 8, true));
  const payload = Number(view.getBigInt64(out + 16, true));
  const len = Number(view.getBigInt64(out + 24, true));
  const text = (inner === 3 || inner === 4) && len !== 0
    ? decoder.decode(new Uint8Array(e.memory.buffer, payload, len))
    : "";
  return { slot: 0, inner, payload, len, text };
}
function showPayloadVariant(inner, payload, len, text) {
  if (inner === 3 || inner === 4) return `[${inner},${text}]`;
  return `[${inner},${payload},${len}]`;
}
function showOptPayload(row) {
  if (row.slot !== 0) return "none";
  return `some:${showPayloadVariant(row.inner, row.payload, row.len, row.text)}`;
}
function freeOptPayload(row) {
  if (row.slot === 0 && (row.inner === 3 || row.inner === 4) && row.payload) {
    e.octo_free(row.payload);
  }
}
function readCResPayloadInt(out) {
  const view = new DataView(e.memory.buffer);
  const tag = Number(view.getBigInt64(out, true));
  const a = Number(view.getBigInt64(out + 8, true));
  const b = Number(view.getBigInt64(out + 16, true));
  const c = Number(view.getBigInt64(out + 24, true));
  if (tag === 0) {
    const text = (a === 3 || a === 4) && c !== 0
      ? decoder.decode(new Uint8Array(e.memory.buffer, b, c))
      : "";
    return { tag: 0, inner: a, payload: b, len: c, value: 0, text };
  }
  return { tag: 1, inner: 0, payload: 0, len: 0, value: a, text: "" };
}
function showResPayloadInt(row) {
  if (row.tag !== 0) return `err:${row.value}`;
  return `ok:${showPayloadVariant(row.inner, row.payload, row.len, row.text)}`;
}
function freeResPayloadInt(row) {
  if (row.tag === 0 && (row.inner === 3 || row.inner === 4) && row.payload) {
    e.octo_free(row.payload);
  }
}
function readCResIntPayload(out) {
  const view = new DataView(e.memory.buffer);
  const tag = Number(view.getBigInt64(out, true));
  const a = Number(view.getBigInt64(out + 8, true));
  const b = Number(view.getBigInt64(out + 16, true));
  const c = Number(view.getBigInt64(out + 24, true));
  if (tag === 0) {
    return { tag: 0, inner: 0, payload: 0, len: 0, value: a, text: "" };
  }
  const text = (a === 3 || a === 4) && c !== 0
    ? decoder.decode(new Uint8Array(e.memory.buffer, b, c))
    : "";
  return { tag: 1, inner: a, payload: b, len: c, value: 0, text };
}
function showResIntPayload(row) {
  if (row.tag === 0) return `ok:${row.value}`;
  return `err:${showPayloadVariant(row.inner, row.payload, row.len, row.text)}`;
}
function freeResIntPayload(row) {
  if (row.tag !== 0 && (row.inner === 3 || row.inner === 4) && row.payload) {
    e.octo_free(row.payload);
  }
}
function readCResPayloadShape(out) {
  const view = new DataView(e.memory.buffer);
  const tag = Number(view.getBigInt64(out, true));
  const a = Number(view.getBigInt64(out + 8, true));
  const b = Number(view.getBigInt64(out + 16, true));
  const c = Number(view.getBigInt64(out + 24, true));
  if (tag === 0) {
    const text = (a === 3 || a === 4) && c !== 0
      ? decoder.decode(new Uint8Array(e.memory.buffer, b, c))
      : "";
    return { tag: 0, inner: a, payload: b, len: c, shapeTag: 0, shapePayload: 0, text };
  }
  return { tag: 1, inner: 0, payload: 0, len: 0, shapeTag: a, shapePayload: b, text: "" };
}
function showResPayloadShape(row) {
  if (row.tag !== 0) return `err:[${row.shapeTag},${row.shapePayload}]`;
  return `ok:${showPayloadVariant(row.inner, row.payload, row.len, row.text)}`;
}
function freeResPayloadShape(row) {
  if (row.tag === 0 && (row.inner === 3 || row.inner === 4) && row.payload) {
    e.octo_free(row.payload);
  }
}
function readCResPayloadBool(out) {
  const view = new DataView(e.memory.buffer);
  const tag = Number(view.getBigInt64(out, true));
  const a = Number(view.getBigInt64(out + 8, true));
  const b = Number(view.getBigInt64(out + 16, true));
  const c = Number(view.getBigInt64(out + 24, true));
  if (tag === 0) {
    const text = (a === 3 || a === 4) && c !== 0
      ? decoder.decode(new Uint8Array(e.memory.buffer, b, c))
      : "";
    return { tag: 0, inner: a, payload: b, len: c, flag: 0, text };
  }
  return { tag: 1, inner: 0, payload: 0, len: 0, flag: a, text: "" };
}
function showResPayloadBool(row) {
  if (row.tag !== 0) return `err:${row.flag}`;
  return `ok:${showPayloadVariant(row.inner, row.payload, row.len, row.text)}`;
}
function freeResPayloadBool(row) {
  if (row.tag === 0 && (row.inner === 3 || row.inner === 4) && row.payload) {
    e.octo_free(row.payload);
  }
}
function allocQwordRows(rows, words) {
  const stride = words * 8;
  const ptr = e.octo_alloc(BigInt(rows.length * stride));
  rows.forEach((row, index) => {
    const view = new DataView(e.memory.buffer);
    row.forEach((word, slot) => {
      view.setBigInt64(ptr + index * stride + slot * 8, BigInt(word), true);
    });
  });
  return { ptr, len: rows.length };
}
function readOptPayloadRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(readCOptPayload(list.ptr + index * 32));
  }
  return rows;
}
function readResPayloadIntRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(readCResPayloadInt(list.ptr + index * 32));
  }
  return rows;
}
function readResIntPayloadRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(readCResIntPayload(list.ptr + index * 32));
  }
  return rows;
}
function readResPayloadShapeRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(readCResPayloadShape(list.ptr + index * 32));
  }
  return rows;
}

const payloadOptEchoOut = e.octo_alloc(32n);
const payloadOptEchoName = allocString("hi");
e.wasm_payload_opt_echo(
  payloadOptEchoOut,
  0n,
  3n,
  BigInt(payloadOptEchoName.ptr),
  BigInt(payloadOptEchoName.len),
);
const payloadOptEcho = readCOptPayload(payloadOptEchoOut);
check(showOptPayload(payloadOptEcho) === "some:[3,hi]", `payload opt echo ${showOptPayload(payloadOptEcho)}`);
console.log(`wasm_payload_opt_echo=${showOptPayload(payloadOptEcho)}`);
freeOptPayload(payloadOptEcho);
e.octo_free(payloadOptEchoOut);

const payloadOptEchoNoneOut = e.octo_alloc(32n);
e.wasm_payload_opt_echo(payloadOptEchoNoneOut, 1n, 0n, 0n, 0n);
const payloadOptEchoNone = readCOptPayload(payloadOptEchoNoneOut);
check(payloadOptEchoNone.slot === 1, `payload opt echo none ${payloadOptEchoNone.slot}`);
console.log(`wasm_payload_opt_echo_none=${showOptPayload(payloadOptEchoNone)}`);
e.octo_free(payloadOptEchoNoneOut);

function callPayloadOptMake(kind, text) {
  const out = e.octo_alloc(32n);
  const s = allocString(text);
  e.wasm_payload_opt_make(out, BigInt(kind), s.ptr, BigInt(s.len));
  e.octo_free(s.ptr);
  const row = readCOptPayload(out);
  return { out, row };
}
{
  const none = callPayloadOptMake(-1, "nm");
  check(showOptPayload(none.row) === "none", `payload opt make none ${showOptPayload(none.row)}`);
  console.log(`wasm_payload_opt_make_none=${showOptPayload(none.row)}`);
  e.octo_free(none.out);
  const empty = callPayloadOptMake(0, "nm");
  check(showOptPayload(empty.row) === "some:[0,0,0]", `payload opt make empty ${showOptPayload(empty.row)}`);
  console.log(`wasm_payload_opt_make_empty=${showOptPayload(empty.row)}`);
  e.octo_free(empty.out);
  const num = callPayloadOptMake(1, "nm");
  check(showOptPayload(num.row) === "some:[1,42,0]", `payload opt make num ${showOptPayload(num.row)}`);
  console.log(`wasm_payload_opt_make_num=${showOptPayload(num.row)}`);
  e.octo_free(num.out);
  const flag = callPayloadOptMake(2, "nm");
  check(showOptPayload(flag.row) === "some:[2,1,0]", `payload opt make flag ${showOptPayload(flag.row)}`);
  console.log(`wasm_payload_opt_make_flag=${showOptPayload(flag.row)}`);
  e.octo_free(flag.out);
  const textRow = callPayloadOptMake(3, "tx");
  check(showOptPayload(textRow.row) === "some:[3,tx]", `payload opt make text ${showOptPayload(textRow.row)}`);
  console.log(`wasm_payload_opt_make_text=${showOptPayload(textRow.row)}`);
  freeOptPayload(textRow.row);
  e.octo_free(textRow.out);
}

const payloadOptLitOut = e.octo_alloc(32n);
e.wasm_payload_opt_lit(payloadOptLitOut);
const payloadOptLit = readCOptPayload(payloadOptLitOut);
check(showOptPayload(payloadOptLit) === "some:[4,lit]", `payload opt lit ${showOptPayload(payloadOptLit)}`);
console.log(`wasm_payload_opt_lit=${showOptPayload(payloadOptLit)}`);
freeOptPayload(payloadOptLit);
e.octo_free(payloadOptLitOut);

const payloadResEchoOkOut = e.octo_alloc(32n);
const payloadResEchoOkName = allocString("ab");
e.wasm_payload_res_echo(
  payloadResEchoOkOut,
  0n,
  3n,
  BigInt(payloadResEchoOkName.ptr),
  BigInt(payloadResEchoOkName.len),
);
const payloadResEchoOk = readCResPayloadInt(payloadResEchoOkOut);
check(showResPayloadInt(payloadResEchoOk) === "ok:[3,ab]", `payload res echo ok ${showResPayloadInt(payloadResEchoOk)}`);
console.log(`wasm_payload_res_echo_ok=${showResPayloadInt(payloadResEchoOk)}`);
freeResPayloadInt(payloadResEchoOk);
e.octo_free(payloadResEchoOkOut);

const payloadResEchoErrOut = e.octo_alloc(32n);
e.wasm_payload_res_echo(payloadResEchoErrOut, 1n, 9n, 0n, 0n);
const payloadResEchoErr = readCResPayloadInt(payloadResEchoErrOut);
check(showResPayloadInt(payloadResEchoErr) === "err:9", `payload res echo err ${showResPayloadInt(payloadResEchoErr)}`);
console.log(`wasm_payload_res_echo_err=${showResPayloadInt(payloadResEchoErr)}`);
e.octo_free(payloadResEchoErrOut);

function callPayloadResMake(ok, text) {
  const out = e.octo_alloc(32n);
  const s = allocString(text);
  e.wasm_payload_res_make(out, ok ? 1 : 0, s.ptr, BigInt(s.len));
  e.octo_free(s.ptr);
  const row = readCResPayloadInt(out);
  return { out, row };
}
{
  const okRow = callPayloadResMake(true, "mn");
  check(showResPayloadInt(okRow.row) === "ok:[3,mn]", `payload res make ok ${showResPayloadInt(okRow.row)}`);
  console.log(`wasm_payload_res_make_ok=${showResPayloadInt(okRow.row)}`);
  freeResPayloadInt(okRow.row);
  e.octo_free(okRow.out);
  const errRow = callPayloadResMake(false, "zz");
  check(showResPayloadInt(errRow.row) === "err:7", `payload res make err ${showResPayloadInt(errRow.row)}`);
  console.log(`wasm_payload_res_make_err=${showResPayloadInt(errRow.row)}`);
  e.octo_free(errRow.out);
}

const payloadResLitOut = e.octo_alloc(32n);
e.wasm_payload_res_lit(payloadResLitOut);
const payloadResLit = readCResPayloadInt(payloadResLitOut);
check(showResPayloadInt(payloadResLit) === "ok:[4,ok!]", `payload res lit ${showResPayloadInt(payloadResLit)}`);
console.log(`wasm_payload_res_lit=${showResPayloadInt(payloadResLit)}`);
freeResPayloadInt(payloadResLit);
e.octo_free(payloadResLitOut);

const payloadResRevOkOut = e.octo_alloc(32n);
e.wasm_payload_res_rev_echo(payloadResRevOkOut, 0n, 5n, 0n, 0n);
const payloadResRevOk = readCResIntPayload(payloadResRevOkOut);
check(showResIntPayload(payloadResRevOk) === "ok:5", `payload res rev ok ${showResIntPayload(payloadResRevOk)}`);
console.log(`wasm_payload_res_rev_echo_ok=${showResIntPayload(payloadResRevOk)}`);
e.octo_free(payloadResRevOkOut);

const payloadResRevErrOut = e.octo_alloc(32n);
const payloadResRevErrName = allocString("re");
e.wasm_payload_res_rev_echo(
  payloadResRevErrOut,
  1n,
  4n,
  BigInt(payloadResRevErrName.ptr),
  BigInt(payloadResRevErrName.len),
);
const payloadResRevErr = readCResIntPayload(payloadResRevErrOut);
check(showResIntPayload(payloadResRevErr) === "err:[4,re]", `payload res rev err ${showResIntPayload(payloadResRevErr)}`);
console.log(`wasm_payload_res_rev_echo_err=${showResIntPayload(payloadResRevErr)}`);
freeResIntPayload(payloadResRevErr);
e.octo_free(payloadResRevErrOut);

const payloadResRevMakeOkOut = e.octo_alloc(32n);
e.wasm_payload_res_rev_make(payloadResRevMakeOkOut, 1, 6n);
const payloadResRevMakeOk = readCResIntPayload(payloadResRevMakeOkOut);
check(showResIntPayload(payloadResRevMakeOk) === "ok:6", `payload res rev make ok ${showResIntPayload(payloadResRevMakeOk)}`);
console.log(`wasm_payload_res_rev_make_ok=${showResIntPayload(payloadResRevMakeOk)}`);
e.octo_free(payloadResRevMakeOkOut);

const payloadResRevMakeErrOut = e.octo_alloc(32n);
e.wasm_payload_res_rev_make(payloadResRevMakeErrOut, 0, 0n);
const payloadResRevMakeErr = readCResIntPayload(payloadResRevMakeErrOut);
check(showResIntPayload(payloadResRevMakeErr) === "err:[4,er]", `payload res rev make err ${showResIntPayload(payloadResRevMakeErr)}`);
console.log(`wasm_payload_res_rev_make_err=${showResIntPayload(payloadResRevMakeErr)}`);
freeResIntPayload(payloadResRevMakeErr);
e.octo_free(payloadResRevMakeErrOut);

const payloadResMixedOkOut = e.octo_alloc(32n);
const payloadResMixedOkName = allocString("mix");
e.wasm_payload_res_mixed_echo(
  payloadResMixedOkOut,
  0n,
  3n,
  BigInt(payloadResMixedOkName.ptr),
  BigInt(payloadResMixedOkName.len),
);
const payloadResMixedOk = readCResPayloadShape(payloadResMixedOkOut);
check(showResPayloadShape(payloadResMixedOk) === "ok:[3,mix]", `payload res mixed ok ${showResPayloadShape(payloadResMixedOk)}`);
console.log(`wasm_payload_res_mixed_echo_ok=${showResPayloadShape(payloadResMixedOk)}`);
freeResPayloadShape(payloadResMixedOk);
e.octo_free(payloadResMixedOkOut);

const payloadResMixedErrOut = e.octo_alloc(32n);
e.wasm_payload_res_mixed_echo(payloadResMixedErrOut, 1n, 2n, 1n, 0n);
const payloadResMixedErr = readCResPayloadShape(payloadResMixedErrOut);
check(showResPayloadShape(payloadResMixedErr) === "err:[2,1]", `payload res mixed err ${showResPayloadShape(payloadResMixedErr)}`);
console.log(`wasm_payload_res_mixed_echo_err=${showResPayloadShape(payloadResMixedErr)}`);
e.octo_free(payloadResMixedErrOut);

const payloadResBoolOkOut = e.octo_alloc(32n);
const payloadResBoolOkName = allocString("bb");
e.wasm_payload_res_bool_echo(
  payloadResBoolOkOut,
  0n,
  3n,
  BigInt(payloadResBoolOkName.ptr),
  BigInt(payloadResBoolOkName.len),
);
const payloadResBoolOk = readCResPayloadBool(payloadResBoolOkOut);
check(showResPayloadBool(payloadResBoolOk) === "ok:[3,bb]", `payload res bool ok ${showResPayloadBool(payloadResBoolOk)}`);
console.log(`wasm_payload_res_bool_echo_ok=${showResPayloadBool(payloadResBoolOk)}`);
freeResPayloadBool(payloadResBoolOk);
e.octo_free(payloadResBoolOkOut);

for (const [flag, expected] of [[1n, "err:1"], [0n, "err:0"]]) {
  const out = e.octo_alloc(32n);
  e.wasm_payload_res_bool_echo(out, 1n, flag, 0n, 0n);
  const row = readCResPayloadBool(out);
  check(showResPayloadBool(row) === expected, `payload res bool err ${showResPayloadBool(row)}`);
  const name = flag === 1n ? "err" : "err_false";
  console.log(`wasm_payload_res_bool_echo_${name}=${showResPayloadBool(row)}`);
  e.octo_free(out);
}

const payloadOptRowsEchoText = allocString("ab");
const payloadOptRowsEchoLit = allocString("lit");
const payloadOptRowsEchoOut = e.octo_alloc(16n);
const payloadOptRowsEchoInput = allocQwordRows(
  [
    [0, 3, BigInt(payloadOptRowsEchoText.ptr), BigInt(payloadOptRowsEchoText.len)],
    [1, 0, 0, 0],
    [0, 4, BigInt(payloadOptRowsEchoLit.ptr), BigInt(payloadOptRowsEchoLit.len)],
  ],
  4,
);
e.wasm_payload_opt_rows_echo(
  payloadOptRowsEchoOut,
  payloadOptRowsEchoInput.ptr,
  BigInt(payloadOptRowsEchoInput.len),
);
const payloadOptRowsEchoList = readCList(payloadOptRowsEchoOut);
const payloadOptRowsEcho = readOptPayloadRows(payloadOptRowsEchoList);
const payloadOptRowsEchoTextRows = payloadOptRowsEcho.map(showOptPayload).join(";");
check(
  payloadOptRowsEchoTextRows === "some:[3,ab];none;some:[4,lit]",
  `payload opt rows echo ${payloadOptRowsEchoTextRows}`,
);
console.log(`wasm_payload_opt_rows_echo=${payloadOptRowsEchoTextRows}`);
for (const row of payloadOptRowsEcho) freeOptPayload(row);
if (payloadOptRowsEchoList.ptr) e.octo_free(payloadOptRowsEchoList.ptr);
e.octo_free(payloadOptRowsEchoOut);

const payloadOptRowsMakeOut = e.octo_alloc(16n);
e.wasm_payload_opt_rows_make(payloadOptRowsMakeOut);
const payloadOptRowsMakeList = readCList(payloadOptRowsMakeOut);
const payloadOptRowsMake = readOptPayloadRows(payloadOptRowsMakeList);
const payloadOptRowsMakeText = payloadOptRowsMake.map(showOptPayload).join(";");
check(
  payloadOptRowsMakeText === "some:[3,ab];none;some:[4,z]",
  `payload opt rows make ${payloadOptRowsMakeText}`,
);
console.log(`wasm_payload_opt_rows_make=${payloadOptRowsMakeText}`);
for (const row of payloadOptRowsMake) freeOptPayload(row);
if (payloadOptRowsMakeList.ptr) e.octo_free(payloadOptRowsMakeList.ptr);
e.octo_free(payloadOptRowsMakeOut);

const payloadResRowsEchoText = allocString("c");
const payloadResRowsEchoOut = e.octo_alloc(16n);
const payloadResRowsEchoInput = allocQwordRows(
  [
    [0, 3, BigInt(payloadResRowsEchoText.ptr), BigInt(payloadResRowsEchoText.len)],
    [1, 4, 0, 0],
    [0, 0, 0, 0],
  ],
  4,
);
e.wasm_payload_res_rows_echo(
  payloadResRowsEchoOut,
  payloadResRowsEchoInput.ptr,
  BigInt(payloadResRowsEchoInput.len),
);
const payloadResRowsEchoList = readCList(payloadResRowsEchoOut);
const payloadResRowsEcho = readResPayloadIntRows(payloadResRowsEchoList);
const payloadResRowsEchoTextRows = payloadResRowsEcho.map(showResPayloadInt).join(";");
check(
  payloadResRowsEchoTextRows === "ok:[3,c];err:4;ok:[0,0,0]",
  `payload res rows echo ${payloadResRowsEchoTextRows}`,
);
console.log(`wasm_payload_res_rows_echo=${payloadResRowsEchoTextRows}`);
for (const row of payloadResRowsEcho) freeResPayloadInt(row);
if (payloadResRowsEchoList.ptr) e.octo_free(payloadResRowsEchoList.ptr);
e.octo_free(payloadResRowsEchoOut);

const payloadResRowsMakeOut = e.octo_alloc(16n);
e.wasm_payload_res_rows_make(payloadResRowsMakeOut);
const payloadResRowsMakeList = readCList(payloadResRowsMakeOut);
const payloadResRowsMake = readResPayloadIntRows(payloadResRowsMakeList);
const payloadResRowsMakeText = payloadResRowsMake.map(showResPayloadInt).join(";");
check(
  payloadResRowsMakeText === "ok:[3,mn];err:8;ok:[0,0,0]",
  `payload res rows make ${payloadResRowsMakeText}`,
);
console.log(`wasm_payload_res_rows_make=${payloadResRowsMakeText}`);
for (const row of payloadResRowsMake) freeResPayloadInt(row);
if (payloadResRowsMakeList.ptr) e.octo_free(payloadResRowsMakeList.ptr);
e.octo_free(payloadResRowsMakeOut);

const payloadResRevRowsEchoText = allocString("ry");
const payloadResRevRowsEchoOut = e.octo_alloc(16n);
const payloadResRevRowsEchoInput = allocQwordRows(
  [
    [0, 2, 0, 0],
    [1, 4, BigInt(payloadResRevRowsEchoText.ptr), BigInt(payloadResRevRowsEchoText.len)],
  ],
  4,
);
e.wasm_payload_res_rev_rows_echo(
  payloadResRevRowsEchoOut,
  payloadResRevRowsEchoInput.ptr,
  BigInt(payloadResRevRowsEchoInput.len),
);
const payloadResRevRowsEchoList = readCList(payloadResRevRowsEchoOut);
const payloadResRevRowsEcho = readResIntPayloadRows(payloadResRevRowsEchoList);
const payloadResRevRowsEchoTextRows = payloadResRevRowsEcho.map(showResIntPayload).join(";");
check(
  payloadResRevRowsEchoTextRows === "ok:2;err:[4,ry]",
  `payload res rev rows echo ${payloadResRevRowsEchoTextRows}`,
);
console.log(`wasm_payload_res_rev_rows_echo=${payloadResRevRowsEchoTextRows}`);
for (const row of payloadResRevRowsEcho) freeResIntPayload(row);
if (payloadResRevRowsEchoList.ptr) e.octo_free(payloadResRevRowsEchoList.ptr);
e.octo_free(payloadResRevRowsEchoOut);

const payloadResMixedRowsEchoText = allocString("mm");
const payloadResMixedRowsEchoOut = e.octo_alloc(16n);
const payloadResMixedRowsEchoInput = allocQwordRows(
  [
    [0, 3, BigInt(payloadResMixedRowsEchoText.ptr), BigInt(payloadResMixedRowsEchoText.len)],
    [1, 1, 5, 0],
  ],
  4,
);
e.wasm_payload_res_mixed_rows_echo(
  payloadResMixedRowsEchoOut,
  payloadResMixedRowsEchoInput.ptr,
  BigInt(payloadResMixedRowsEchoInput.len),
);
const payloadResMixedRowsEchoList = readCList(payloadResMixedRowsEchoOut);
const payloadResMixedRowsEcho = readResPayloadShapeRows(payloadResMixedRowsEchoList);
const payloadResMixedRowsEchoTextRows = payloadResMixedRowsEcho.map(showResPayloadShape).join(";");
check(
  payloadResMixedRowsEchoTextRows === "ok:[3,mm];err:[1,5]",
  `payload res mixed rows echo ${payloadResMixedRowsEchoTextRows}`,
);
console.log(`wasm_payload_res_mixed_rows_echo=${payloadResMixedRowsEchoTextRows}`);
for (const row of payloadResMixedRowsEcho) freeResPayloadShape(row);
if (payloadResMixedRowsEchoList.ptr) e.octo_free(payloadResMixedRowsEchoList.ptr);
e.octo_free(payloadResMixedRowsEchoOut);


// D430: mixed plain scalar and user-struct Result payloads and rows.
function readCResAffInt(out) {
  const view = new DataView(e.memory.buffer);
  const tag = Number(view.getBigInt64(out, true));
  const a = Number(view.getBigInt64(out + 8, true));
  const b = Number(view.getBigInt64(out + 16, true));
  const c = Number(view.getBigInt64(out + 24, true));
  if (tag === 0) {
    const text = c ? decoder.decode(new Uint8Array(e.memory.buffer, b, c)) : "";
    return { tag: 0, id: a, err: 0, ptr: b, len: c, text };
  }
  return { tag: 1, id: 0, err: a, ptr: 0, len: 0, text: "" };
}
function showResAffInt(row) {
  if (row.tag !== 0) return `err:${row.err}`;
  return `ok:[${row.id},${row.text}]`;
}
function freeResAffInt(row) {
  if (row.tag === 0 && row.ptr) e.octo_free(row.ptr);
}
function readCResIntAff(out) {
  const view = new DataView(e.memory.buffer);
  const tag = Number(view.getBigInt64(out, true));
  const a = Number(view.getBigInt64(out + 8, true));
  const b = Number(view.getBigInt64(out + 16, true));
  const c = Number(view.getBigInt64(out + 24, true));
  if (tag === 0) {
    return { tag: 0, value: a, id: 0, ptr: 0, len: 0, text: "" };
  }
  const text = c ? decoder.decode(new Uint8Array(e.memory.buffer, b, c)) : "";
  return { tag: 1, value: 0, id: a, ptr: b, len: c, text };
}
function showResIntAff(row) {
  if (row.tag === 0) return `ok:${row.value}`;
  return `err:[${row.id},${row.text}]`;
}
function freeResIntAff(row) {
  if (row.tag !== 0 && row.ptr) e.octo_free(row.ptr);
}
function readResAffIntRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(readCResAffInt(list.ptr + index * 32));
  }
  return rows;
}
const msOut = e.octo_alloc(24n);
e.wasm_mixed_struct_ok(msOut);
const msOk = readCWordsRow(msOut, 3);
check(msOk.join(",") === "0,5,0", `mixed struct ok ${msOk}`);
console.log(`wasm_mixed_struct_ok=${msOk.join(",")}`);
e.wasm_mixed_struct_err(msOut);
const msErr = readCWordsRow(msOut, 3);
check(msErr.join(",") === "1,-6,0", `mixed struct err ${msErr}`);
console.log(`wasm_mixed_struct_err=${msErr.join(",")}`);
e.wasm_mixed_struct_echo(msOut, 0n, 9n, 99n);
const msEchoOk = readCWordsRow(msOut, 3);
check(msEchoOk.join(",") === "0,9,0", `mixed struct echo ok ${msEchoOk}`);
console.log(`wasm_mixed_struct_echo_ok=${msEchoOk.join(",")}`);
e.wasm_mixed_struct_echo(msOut, 7n, -4n, 99n);
const msEchoErr = readCWordsRow(msOut, 3);
check(msEchoErr.join(",") === "1,-4,0", `mixed struct echo err ${msEchoErr}`);
console.log(`wasm_mixed_struct_echo_err=${msEchoErr.join(",")}`);
e.octo_free(msOut);

const mbOut = e.octo_alloc(32n);
e.wasm_mixed_struct_big_ok(mbOut);
const mbOk = readCWordsRow(mbOut, 4);
check(mbOk.join(",") === "0,1,1,3", `mixed big ok ${mbOk}`);
console.log(`wasm_mixed_struct_big_ok=${mbOk.join(",")}`);
e.wasm_mixed_struct_big_err(mbOut);
const mbErr = readCWordsRow(mbOut, 4);
check(mbErr.join(",") === "1,1,0,0", `mixed big err ${mbErr}`);
console.log(`wasm_mixed_struct_big_err=${mbErr.join(",")}`);
e.wasm_mixed_struct_big_echo(mbOut, 0n, 2n, 0n, 5n);
const mbEchoOk = readCWordsRow(mbOut, 4);
check(mbEchoOk.join(",") === "0,2,0,5", `mixed big echo ok ${mbEchoOk}`);
console.log(`wasm_mixed_struct_big_echo_ok=${mbEchoOk.join(",")}`);
e.wasm_mixed_struct_big_echo(mbOut, 5n, 2n, 1n, 5n);
const mbEchoErr = readCWordsRow(mbOut, 4);
check(mbEchoErr.join(",") === "1,1,0,0", `mixed big echo err ${mbEchoErr}`);
console.log(`wasm_mixed_struct_big_echo_err=${mbEchoErr.join(",")}`);
e.octo_free(mbOut);

const mibOut = e.octo_alloc(32n);
e.wasm_mixed_struct_int_big_ok(mibOut);
const mibOk = readCWordsRow(mibOut, 4);
check(mibOk.join(",") === "0,-9,0,0", `mixed int big ok ${mibOk}`);
console.log(`wasm_mixed_struct_int_big_ok=${mibOk.join(",")}`);
e.wasm_mixed_struct_int_big_err(mibOut);
const mibErr = readCWordsRow(mibOut, 4);
check(mibErr.join(",") === "1,3,1,6", `mixed int big err ${mibErr}`);
console.log(`wasm_mixed_struct_int_big_err=${mibErr.join(",")}`);
e.wasm_mixed_struct_int_big_echo(mibOut, 0n, 12n, 99n, 99n);
const mibEchoOk = readCWordsRow(mibOut, 4);
check(mibEchoOk.join(",") === "0,12,0,0", `mixed int big echo ok ${mibEchoOk}`);
console.log(`wasm_mixed_struct_int_big_echo_ok=${mibEchoOk.join(",")}`);
e.wasm_mixed_struct_int_big_echo(mibOut, 5n, 3n, 1n, 6n);
const mibEchoErr = readCWordsRow(mibOut, 4);
check(mibEchoErr.join(",") === "1,3,1,6", `mixed int big echo err ${mibEchoErr}`);
console.log(`wasm_mixed_struct_int_big_echo_err=${mibEchoErr.join(",")}`);
e.octo_free(mibOut);

const maffOut = e.octo_alloc(32n);
const maffName = allocString("hi");
e.wasm_mixed_struct_aff_echo(maffOut, 0n, 7n, BigInt(maffName.ptr), BigInt(maffName.len));
const maffEchoOk = readCResAffInt(maffOut);
check(showResAffInt(maffEchoOk) === "ok:[7,hi]", `mixed aff echo ok ${showResAffInt(maffEchoOk)}`);
console.log(`wasm_mixed_struct_aff_echo_ok=${showResAffInt(maffEchoOk)}`);
freeResAffInt(maffEchoOk);
e.wasm_mixed_struct_aff_echo(maffOut, 5n, 12n, 0n, 0n);
const maffEchoErr = readCResAffInt(maffOut);
check(showResAffInt(maffEchoErr) === "err:12", `mixed aff echo err ${showResAffInt(maffEchoErr)}`);
console.log(`wasm_mixed_struct_aff_echo_err=${showResAffInt(maffEchoErr)}`);
const maffName2 = allocString("ok");
e.wasm_mixed_struct_aff_make(maffOut, 1, maffName2.ptr, BigInt(maffName2.len));
e.octo_free(maffName2.ptr);
const maffMakeOk = readCResAffInt(maffOut);
check(showResAffInt(maffMakeOk) === "ok:[7,ok]", `mixed aff make ok ${showResAffInt(maffMakeOk)}`);
console.log(`wasm_mixed_struct_aff_make_ok=${showResAffInt(maffMakeOk)}`);
freeResAffInt(maffMakeOk);
const maffErrName = allocString("no");
e.wasm_mixed_struct_aff_make(maffOut, 0, maffErrName.ptr, BigInt(maffErrName.len));
e.octo_free(maffErrName.ptr);
const maffMakeErr = readCResAffInt(maffOut);
check(showResAffInt(maffMakeErr) === "err:12", `mixed aff make err ${showResAffInt(maffMakeErr)}`);
console.log(`wasm_mixed_struct_aff_make_err=${showResAffInt(maffMakeErr)}`);
e.octo_free(maffOut);

const mrevOut = e.octo_alloc(32n);
e.wasm_mixed_struct_aff_rev_echo(mrevOut, 0n, 15n, 0n, 0n);
const mrevEchoOk = readCResIntAff(mrevOut);
check(showResIntAff(mrevEchoOk) === "ok:15", `mixed rev echo ok ${showResIntAff(mrevEchoOk)}`);
console.log(`wasm_mixed_struct_aff_rev_echo_ok=${showResIntAff(mrevEchoOk)}`);
const mrevName = allocString("zz");
e.wasm_mixed_struct_aff_rev_echo(mrevOut, 5n, 9n, BigInt(mrevName.ptr), BigInt(mrevName.len));
const mrevEchoErr = readCResIntAff(mrevOut);
check(showResIntAff(mrevEchoErr) === "err:[9,zz]", `mixed rev echo err ${showResIntAff(mrevEchoErr)}`);
console.log(`wasm_mixed_struct_aff_rev_echo_err=${showResIntAff(mrevEchoErr)}`);
freeResIntAff(mrevEchoErr);
const mrevMakeName = allocString("mm");
e.wasm_mixed_struct_aff_rev_make(mrevOut, 1, mrevMakeName.ptr, BigInt(mrevMakeName.len));
e.octo_free(mrevMakeName.ptr);
const mrevMakeOk = readCResIntAff(mrevOut);
check(showResIntAff(mrevMakeOk) === "ok:15", `mixed rev make ok ${showResIntAff(mrevMakeOk)}`);
console.log(`wasm_mixed_struct_aff_rev_make_ok=${showResIntAff(mrevMakeOk)}`);
const mrevMakeErrName = allocString("er");
e.wasm_mixed_struct_aff_rev_make(mrevOut, 0, mrevMakeErrName.ptr, BigInt(mrevMakeErrName.len));
e.octo_free(mrevMakeErrName.ptr);
const mrevMakeErr = readCResIntAff(mrevOut);
check(showResIntAff(mrevMakeErr) === "err:[9,er]", `mixed rev make err ${showResIntAff(mrevMakeErr)}`);
console.log(`wasm_mixed_struct_aff_rev_make_err=${showResIntAff(mrevMakeErr)}`);
freeResIntAff(mrevMakeErr);
e.octo_free(mrevOut);

const msrEchoOut = e.octo_alloc(16n);
const msrEchoInput = allocQwordRows([[0, 1, 0], [1, 2, 99], [0, 3, 0]], 3);
e.wasm_mixed_struct_small_rows_echo(msrEchoOut, msrEchoInput.ptr, BigInt(msrEchoInput.len));
const msrEchoList = readCList(msrEchoOut);
const msrEchoText = readCWordsRowList(msrEchoList, 3);
check(msrEchoText === "3:[0,1,0];[1,2,0];[0,3,0]", `mixed small rows echo ${msrEchoText}`);
console.log(`wasm_mixed_struct_small_rows_echo=${msrEchoText}`);
if (msrEchoList.ptr) e.octo_free(msrEchoList.ptr);
e.octo_free(msrEchoOut);
const msrMakeOut = e.octo_alloc(16n);
e.wasm_mixed_struct_small_rows_make(msrMakeOut);
const msrMakeList = readCList(msrMakeOut);
const msrMakeText = readCWordsRowList(msrMakeList, 3);
check(msrMakeText === "3:[0,1,0];[1,2,0];[0,3,0]", `mixed small rows make ${msrMakeText}`);
console.log(`wasm_mixed_struct_small_rows_make=${msrMakeText}`);
if (msrMakeList.ptr) e.octo_free(msrMakeList.ptr);
e.octo_free(msrMakeOut);

const mbrEchoOut = e.octo_alloc(16n);
const mbrEchoInput = allocQwordRows([[0, 1, 1, 3], [5, 0, 0, 0]], 4);
e.wasm_mixed_struct_big_rows_echo(mbrEchoOut, mbrEchoInput.ptr, BigInt(mbrEchoInput.len));
const mbrEchoList = readCList(mbrEchoOut);
const mbrEchoText = readCWordsRowList(mbrEchoList, 4);
check(mbrEchoText === "2:[0,1,1,3];[1,0,0,0]", `mixed big rows echo ${mbrEchoText}`);
console.log(`wasm_mixed_struct_big_rows_echo=${mbrEchoText}`);
if (mbrEchoList.ptr) e.octo_free(mbrEchoList.ptr);
e.octo_free(mbrEchoOut);
const mbrMakeOut = e.octo_alloc(16n);
e.wasm_mixed_struct_big_rows_make(mbrMakeOut);
const mbrMakeList = readCList(mbrMakeOut);
const mbrMakeText = readCWordsRowList(mbrMakeList, 4);
check(mbrMakeText === "2:[0,1,1,3];[1,0,0,0]", `mixed big rows make ${mbrMakeText}`);
console.log(`wasm_mixed_struct_big_rows_make=${mbrMakeText}`);
if (mbrMakeList.ptr) e.octo_free(mbrMakeList.ptr);
e.octo_free(mbrMakeOut);

const marEchoText = allocString("mm");
const marEchoOut = e.octo_alloc(16n);
const marEchoInput = allocQwordRows(
  [[0, 3, marEchoText.ptr, BigInt(marEchoText.len)], [1, 5, 0, 0]],
  4,
);
e.wasm_mixed_struct_aff_rows_echo(marEchoOut, marEchoInput.ptr, BigInt(marEchoInput.len));
const marEchoList = readCList(marEchoOut);
const marEchoRows = readResAffIntRows(marEchoList);
const marEchoRendered = marEchoRows.map(showResAffInt).join(";");
check(marEchoRendered === "ok:[3,mm];err:5", `mixed aff rows echo ${marEchoRendered}`);
console.log(`wasm_mixed_struct_aff_rows_echo=${marEchoRendered}`);
for (const row of marEchoRows) freeResAffInt(row);
if (marEchoList.ptr) e.octo_free(marEchoList.ptr);
e.octo_free(marEchoOut);
const marMakeOut = e.octo_alloc(16n);
e.wasm_mixed_struct_aff_rows_make(marMakeOut);
const marMakeList = readCList(marMakeOut);
const marMakeRows = readResAffIntRows(marMakeList);
const marMakeRendered = marMakeRows.map(showResAffInt).join(";");
check(marMakeRendered === "ok:[4,cd];err:5;ok:[6,z]", `mixed aff rows make ${marMakeRendered}`);
console.log(`wasm_mixed_struct_aff_rows_make=${marMakeRendered}`);
for (const row of marMakeRows) freeResAffInt(row);
if (marMakeList.ptr) e.octo_free(marMakeList.ptr);
e.octo_free(marMakeOut);

function readPayloadAt(base) {
  const view = dv();
  const tag = Number(view.getBigInt64(base, true));
  if (tag === 0) return { tag: 0 };
  if (tag === 1) {
    const ptr = Number(view.getBigInt64(base + 8, true));
    const len = Number(view.getBigInt64(base + 16, true));
    const n = Number(view.getBigInt64(base + 24, true));
    const text = len ? decoder.decode(new Uint8Array(e.memory.buffer, ptr, len)) : "";
    return { tag: 1, ptr, len, n, text };
  }
  const flag = Number(view.getBigInt64(base + 8, true));
  const p1 = Number(view.getBigInt64(base + 16, true));
  const l1 = Number(view.getBigInt64(base + 24, true));
  const n = Number(view.getBigInt64(base + 32, true));
  const p2 = Number(view.getBigInt64(base + 40, true));
  const l2 = Number(view.getBigInt64(base + 48, true));
  const s1 = l1 ? decoder.decode(new Uint8Array(e.memory.buffer, p1, l1)) : "";
  const s2 = l2 ? decoder.decode(new Uint8Array(e.memory.buffer, p2, l2)) : "";
  return { tag: 2, flag, p1, l1, s1, n, p2, l2, s2 };
}
function showPayloadAt(base) {
  const row = readPayloadAt(base);
  if (row.tag === 0) return "empty";
  if (row.tag === 1) return `pair:${row.text},${row.n}`;
  return `wide:${row.flag},${row.s1},${row.n},${row.s2}`;
}
function freePayloadAt(base) {
  const row = readPayloadAt(base);
  if (row.tag === 1 && row.ptr) e.octo_free(row.ptr);
  if (row.tag === 2) {
    if (row.p1) e.octo_free(row.p1);
    if (row.p2) e.octo_free(row.p2);
  }
}
const mfOut = e.octo_alloc(64n);
e.wasm_mf_val_pair(mfOut);
const mfPair = showPayloadAt(mfOut);
check(mfPair === "pair:ab,7", `mf val pair ${mfPair}`);
console.log(`wasm_mf_val_pair=${mfPair}`);
freePayloadAt(mfOut);
const mfName = allocString("name");
e.wasm_mf_val_wide(mfOut, 1, 9n, mfName.ptr, BigInt(mfName.len));
e.octo_free(mfName.ptr);
const mfWide = showPayloadAt(mfOut);
check(mfWide === "wide:1,name,9,lit", `mf val wide ${mfWide}`);
console.log(`wasm_mf_val_wide=${mfWide}`);
freePayloadAt(mfOut);
e.wasm_mf_val_empty(mfOut);
const mfEmpty = showPayloadAt(mfOut);
check(mfEmpty === "empty", `mf val empty ${mfEmpty}`);
console.log(`wasm_mf_val_empty=${mfEmpty}`);
const mfPairInText = allocString("xy");
e.wasm_mf_val_echo(mfOut, 1n, BigInt(mfPairInText.ptr), BigInt(mfPairInText.len), 3n, 99n, 99n, 99n);
const mfEchoPair = showPayloadAt(mfOut);
check(mfEchoPair === "pair:xy,3", `mf val echo pair ${mfEchoPair}`);
console.log(`wasm_mf_val_echo_pair=${mfEchoPair}`);
freePayloadAt(mfOut);
const mfW1 = allocString("xz");
const mfW2 = allocString("qr");
e.wasm_mf_val_echo(
  mfOut,
  2n,
  5n,
  BigInt(mfW1.ptr),
  BigInt(mfW1.len),
  7n,
  BigInt(mfW2.ptr),
  BigInt(mfW2.len),
);
const mfEchoWide = showPayloadAt(mfOut);
check(mfEchoWide === "wide:1,xz,7,qr", `mf val echo wide ${mfEchoWide}`);
console.log(`wasm_mf_val_echo_wide=${mfEchoWide}`);
freePayloadAt(mfOut);

const mfOptText = allocString("op");
e.wasm_mf_opt_echo(
  mfOut,
  0n,
  1n,
  BigInt(mfOptText.ptr),
  BigInt(mfOptText.len),
  4n,
  0n,
  0n,
  0n,
);
const mfOptSome = readCWordsRow(mfOut, 8);
const mfOptSomeRendered = `${mfOptSome.slice(0, 5).join(",")}:${showPayloadAt(mfOut + 8)}`;
check(mfOptSome[0] === 0 && showPayloadAt(mfOut + 8) === "pair:op,4", `mf opt echo some ${mfOptSome}`);
console.log(`wasm_mf_opt_echo_some=some:${showPayloadAt(mfOut + 8)}`);
freePayloadAt(mfOut + 8);
e.wasm_mf_opt_echo(mfOut, 7n, 99n, 99n, 99n, 99n, 99n, 99n, 99n);
const mfOptNone = readCWordsRow(mfOut, 8);
check(mfOptNone.join(",") === "1,0,0,0,0,0,0,0", `mf opt echo none ${mfOptNone}`);
console.log(`wasm_mf_opt_echo_none=${mfOptNone.join(",")}`);
const mfOptName = allocString("gh");
e.wasm_mf_opt_some(mfOut, 1, 3n, mfOptName.ptr, BigInt(mfOptName.len));
e.octo_free(mfOptName.ptr);
const mfOptMake = showPayloadAt(mfOut + 8);
check(mfOptMake === "wide:1,gh,3,end", `mf opt some ${mfOptMake}`);
console.log(`wasm_mf_opt_some=some:${mfOptMake}`);
freePayloadAt(mfOut + 8);
e.wasm_mf_opt_none(mfOut);
const mfOptNoneMake = readCWordsRow(mfOut, 8);
check(mfOptNoneMake.join(",") === "1,0,0,0,0,0,0,0", `mf opt none make ${mfOptNoneMake}`);
console.log(`wasm_mf_opt_none=none:${mfOptNoneMake.join(",")}`);

const mfResText = allocString("rs");
e.wasm_mf_res_echo(
  mfOut,
  0n,
  1n,
  BigInt(mfResText.ptr),
  BigInt(mfResText.len),
  6n,
  0n,
  0n,
  0n,
);
const mfResOk = `${readCWordsRow(mfOut, 8)[0]}:${showPayloadAt(mfOut + 8)}`;
check(mfResOk === "0:pair:rs,6", `mf res echo ok ${mfResOk}`);
console.log(`wasm_mf_res_echo_ok=ok:${showPayloadAt(mfOut + 8)}`);
freePayloadAt(mfOut + 8);
e.wasm_mf_res_echo(mfOut, 7n, 12n, 99n, 99n, 99n, 99n, 99n, 99n);
const mfResErr = readCWordsRow(mfOut, 8);
check(mfResErr.join(",") === "1,12,0,0,0,0,0,0", `mf res echo err ${mfResErr}`);
console.log(`wasm_mf_res_echo_err=${mfResErr.join(",")}`);
e.wasm_mf_res_ok(mfOut);
const mfResMakeOk = showPayloadAt(mfOut + 8);
check(readCWordsRow(mfOut, 8)[0] === 0 && mfResMakeOk === "pair:rs,5", `mf res ok ${mfResMakeOk}`);
console.log(`wasm_mf_res_ok=ok:${mfResMakeOk}`);
freePayloadAt(mfOut + 8);
e.wasm_mf_res_err(mfOut);
const mfResMakeErr = readCWordsRow(mfOut, 8);
check(mfResMakeErr.join(",") === "1,-8,0,0,0,0,0,0", `mf res err ${mfResMakeErr}`);
console.log(`wasm_mf_res_err=${mfResMakeErr.join(",")}`);

const mfEchoRowText = allocString("xy");
const mfWideP1 = allocString("xz");
const mfWideP2 = allocString("qr");
const mfRowsIn = allocQwordRows(
  [
    [0, 0, 0, 0, 0, 0, 0],
    [1, mfEchoRowText.ptr, mfEchoRowText.len, 3, 0, 0, 0],
    [2, 1, mfWideP1.ptr, mfWideP1.len, 7, mfWideP2.ptr, mfWideP2.len],
  ],
  7,
);
const mfRowsEchoOut = e.octo_alloc(16n);
e.wasm_mf_rows_echo(mfRowsEchoOut, mfRowsIn.ptr, BigInt(mfRowsIn.len));
const mfRowsEchoList = readCList(mfRowsEchoOut);
const mfRowsEchoRendered = [];
for (let index = 0; index < mfRowsEchoList.len; index += 1) {
  const base = mfRowsEchoList.ptr + index * 56;
  mfRowsEchoRendered.push(showPayloadAt(base));
  freePayloadAt(base);
}
const mfRowsEchoText = `${mfRowsEchoList.len}:${mfRowsEchoRendered.join(";")}`;
check(mfRowsEchoText === "3:empty;pair:xy,3;wide:1,xz,7,qr", `mf rows echo ${mfRowsEchoText}`);
console.log(`wasm_mf_rows_echo=${mfRowsEchoText}`);
if (mfRowsEchoList.ptr) e.octo_free(mfRowsEchoList.ptr);
e.octo_free(mfRowsEchoOut);
const mfRowsMakeOut = e.octo_alloc(16n);
e.wasm_mf_rows_make(mfRowsMakeOut);
const mfRowsMakeList = readCList(mfRowsMakeOut);
const mfRowsMakeRendered = [];
for (let index = 0; index < mfRowsMakeList.len; index += 1) {
  const base = mfRowsMakeList.ptr + index * 56;
  mfRowsMakeRendered.push(showPayloadAt(base));
  freePayloadAt(base);
}
const mfRowsMakeText = `${mfRowsMakeList.len}:${mfRowsMakeRendered.join(";")}`;
check(mfRowsMakeText === "3:empty;pair:mn,1;wide:1,op,2,q", `mf rows make ${mfRowsMakeText}`);
console.log(`wasm_mf_rows_make=${mfRowsMakeText}`);
if (mfRowsMakeList.ptr) e.octo_free(mfRowsMakeList.ptr);
e.octo_free(mfRowsMakeOut);
function showOptWPayloadAt(base) {
  const words = readCWordsRow(base, 8);
  if (words[0] === 0) return `some:${showPayloadAt(base + 8)}`;
  return `none:${words.slice(1).join(",")}`;
}
function showOOAt(base) {
  const words = readCWordsRow(base, 9);
  if (words[0] !== 0) return `none:${words.slice(1).join(",")}`;
  return `some:${showOptWPayloadAt(base + 8)}`;
}
function showROPTinyAt(base) {
  const words = readCWordsRow(base, 9);
  if (words[0] === 0) return `ok:${showOptWPayloadAt(base + 8)}`;
  return `err:${words.slice(1).join(",")}`;
}
function showResUnitAt(base) {
  const words = readCWordsRow(base, 4);
  const tag = words[0] === 0 ? "ok" : "err";
  const opt = words[1] === 0 ? `some:${words[2]}` : `none:${words.slice(2).join(",")}`;
  return `${tag}:${opt}`;
}
function freeOOAt(base) {
  const words = readCWordsRow(base, 9);
  if (words[0] === 0 && words[1] === 0) freePayloadAt(base + 16);
}
function freeROPTinyAt(base) {
  const words = readCWordsRow(base, 9);
  if (words[0] === 0 && words[1] === 0) freePayloadAt(base + 16);
}
// D432: nested enum-shaped Option/Result compositions over user enums.
const nnOut = e.octo_alloc(96n);
e.wasm_nested_oo_make_some(nnOut);
const nnMakeSome = showOOAt(nnOut);
check(nnMakeSome === "some:some:pair:ab,7", `nested oo make some ${nnMakeSome}`);
console.log(`wasm_nested_oo_make_some=${nnMakeSome}`);
freeOOAt(nnOut);
e.wasm_nested_oo_make_nested_none(nnOut);
const nnMakeNestedNone = showOOAt(nnOut);
check(nnMakeNestedNone === "some:none:0,0,0,0,0,0,0", `nested oo make nested none ${nnMakeNestedNone}`);
console.log(`wasm_nested_oo_make_nested_none=${nnMakeNestedNone}`);
e.wasm_nested_oo_make_none(nnOut);
const nnMakeNone = showOOAt(nnOut);
check(nnMakeNone === "none:0,0,0,0,0,0,0,0", `nested oo make none ${nnMakeNone}`);
console.log(`wasm_nested_oo_make_none=${nnMakeNone}`);
const nnText = allocString("hi");
e.wasm_nested_oo_echo(nnOut, 0n, 0n, 1n, BigInt(nnText.ptr), BigInt(nnText.len), 41n, 0n, 0n, 0n);
const nnEchoSome = showOOAt(nnOut);
check(nnEchoSome === "some:some:pair:hi,41", `nested oo echo some ${nnEchoSome}`);
console.log(`wasm_nested_oo_echo_some=${nnEchoSome}`);
freeOOAt(nnOut);
e.wasm_nested_oo_echo(nnOut, 7n, 99n, 98n, 97n, 96n, 95n, 94n, 93n, 92n);
const nnEchoNone = showOOAt(nnOut);
check(nnEchoNone === "none:0,0,0,0,0,0,0,0", `nested oo echo none ${nnEchoNone}`);
console.log(`wasm_nested_oo_echo_none=${nnEchoNone}`);

e.wasm_nested_rop_make_ok(nnOut);
const nnRopOk = showROPTinyAt(nnOut);
check(nnRopOk === "ok:some:wide:1,cd,9,lit", `nested rop make ok ${nnRopOk}`);
console.log(`wasm_nested_rop_make_ok=${nnRopOk}`);
freeROPTinyAt(nnOut);
e.wasm_nested_rop_make_err(nnOut);
const nnRopErr = showROPTinyAt(nnOut);
check(nnRopErr === "err:2,1,-4,0,0,0,0,0", `nested rop make err ${nnRopErr}`);
console.log(`wasm_nested_rop_make_err=${nnRopErr}`);
const nnP1 = allocString("xy");
const nnP2 = allocString("z");
e.wasm_nested_rop_echo(
  nnOut,
  0n,
  0n,
  2n,
  1n,
  BigInt(nnP1.ptr),
  BigInt(nnP1.len),
  3n,
  BigInt(nnP2.ptr),
  BigInt(nnP2.len),
);
const nnRopEchoOk = showROPTinyAt(nnOut);
check(nnRopEchoOk === "ok:some:wide:1,xy,3,z", `nested rop echo ok ${nnRopEchoOk}`);
console.log(`wasm_nested_rop_echo_ok=${nnRopEchoOk}`);
freeROPTinyAt(nnOut);
e.wasm_nested_rop_echo(nnOut, 1n, 99n, 5n, 7n, 0n, 0n, 0n, 0n, 0n);
const nnRopEchoErr = showROPTinyAt(nnOut);
check(nnRopEchoErr === "err:2,1,7,0,0,0,0,0", `nested rop echo err ${nnRopEchoErr}`);
console.log(`wasm_nested_rop_echo_err=${nnRopEchoErr}`);

e.wasm_nested_os_make_some(nnOut);
const nnOsMakeSome = readCWordsRow(nnOut, 4);
check(nnOsMakeSome.join(",") === "0,2,1,8", `nested os make some ${nnOsMakeSome}`);
console.log(`wasm_nested_os_make_some=${nnOsMakeSome.join(",")}`);
e.wasm_nested_os_make_none(nnOut);
const nnOsMakeNone = readCWordsRow(nnOut, 4);
check(nnOsMakeNone.join(",") === "1,0,0,0", `nested os make none ${nnOsMakeNone}`);
console.log(`wasm_nested_os_make_none=${nnOsMakeNone.join(",")}`);
e.wasm_nested_os_echo(nnOut, 0n, 2n, 1n, 6n);
const nnOsEchoSome = readCWordsRow(nnOut, 4);
check(nnOsEchoSome.join(",") === "0,2,1,6", `nested os echo some ${nnOsEchoSome}`);
console.log(`wasm_nested_os_echo_some=${nnOsEchoSome.join(",")}`);
e.wasm_nested_os_echo(nnOut, 7n, 99n, 99n, 99n);
const nnOsEchoNone = readCWordsRow(nnOut, 4);
check(nnOsEchoNone.join(",") === "1,0,0,0", `nested os echo none ${nnOsEchoNone}`);
console.log(`wasm_nested_os_echo_none=${nnOsEchoNone.join(",")}`);

e.wasm_nested_ru_make_ok(nnOut);
const nnRuOk = showResUnitAt(nnOut);
check(nnRuOk === "ok:some:1", `nested ru make ok ${nnRuOk}`);
console.log(`wasm_nested_ru_make_ok=${nnRuOk}`);
e.wasm_nested_ru_make_err(nnOut);
const nnRuErr = showResUnitAt(nnOut);
check(nnRuErr === "err:some:0", `nested ru make err ${nnRuErr}`);
console.log(`wasm_nested_ru_make_err=${nnRuErr}`);
e.wasm_nested_ru_echo(nnOut, 0n, 0n, 7n, 9n);
const nnRuEchoClamp = showResUnitAt(nnOut);
check(nnRuEchoClamp === "ok:some:1", `nested ru echo clamp ${nnRuEchoClamp}`);
console.log(`wasm_nested_ru_echo_clamp=${nnRuEchoClamp}`);
e.wasm_nested_ru_echo(nnOut, 0n, 1n, 0n, 0n);
const nnRuEchoNone = showResUnitAt(nnOut);
check(nnRuEchoNone === "ok:none:0,0", `nested ru echo none ${nnRuEchoNone}`);
console.log(`wasm_nested_ru_echo_none=${nnRuEchoNone}`);

const nnRowsText = allocString("ab");
const nnOoRowsIn = allocQwordRows(
  [
    [0, 0, 1, nnRowsText.ptr, nnRowsText.len, 5, 0, 0, 0],
    [0, 1, 0, 0, 0, 0, 0, 0, 0],
    [1, 9, 9, 9, 9, 9, 9, 9, 9],
  ],
  9,
);
const nnOoRowsOut = e.octo_alloc(16n);
e.wasm_nested_oo_rows_echo(nnOoRowsOut, nnOoRowsIn.ptr, BigInt(nnOoRowsIn.len));
const nnOoRowsList = readCList(nnOoRowsOut);
const nnOoRowsRendered = [];
for (let index = 0; index < nnOoRowsList.len; index += 1) {
  const base = nnOoRowsList.ptr + index * 72;
  nnOoRowsRendered.push(showOOAt(base));
  freeOOAt(base);
}
const nnOoRowsEchoText = `${nnOoRowsList.len}:${nnOoRowsRendered.join(";")}`;
check(nnOoRowsEchoText === "3:some:some:pair:ab,5;some:none:0,0,0,0,0,0,0;none:0,0,0,0,0,0,0,0", `nested oo rows echo ${nnOoRowsEchoText}`);
console.log(`wasm_nested_oo_rows_echo=${nnOoRowsEchoText}`);
if (nnOoRowsList.ptr) e.octo_free(nnOoRowsList.ptr);
e.octo_free(nnOoRowsOut);
const nnOoRowsMakeOut = e.octo_alloc(16n);
e.wasm_nested_oo_rows_make(nnOoRowsMakeOut);
const nnOoRowsMakeList = readCList(nnOoRowsMakeOut);
const nnOoRowsMakeRendered = [];
for (let index = 0; index < nnOoRowsMakeList.len; index += 1) {
  const base = nnOoRowsMakeList.ptr + index * 72;
  nnOoRowsMakeRendered.push(showOOAt(base));
  freeOOAt(base);
}
const nnOoRowsMakeText = `${nnOoRowsMakeList.len}:${nnOoRowsMakeRendered.join(";")}`;
check(nnOoRowsMakeText === "3:some:some:pair:ij,3;some:none:0,0,0,0,0,0,0;none:0,0,0,0,0,0,0,0", `nested oo rows make ${nnOoRowsMakeText}`);
console.log(`wasm_nested_oo_rows_make=${nnOoRowsMakeText}`);
if (nnOoRowsMakeList.ptr) e.octo_free(nnOoRowsMakeList.ptr);
e.octo_free(nnOoRowsMakeOut);

const nnRopText = allocString("cd");
const nnRopRowsIn = allocQwordRows(
  [
    [0, 0, 1, nnRopText.ptr, nnRopText.len, 2, 0, 0, 0],
    [1, 2, 1, -4, 0, 0, 0, 0, 0],
  ],
  9,
);
const nnRopRowsOut = e.octo_alloc(16n);
e.wasm_nested_rop_rows_echo(nnRopRowsOut, nnRopRowsIn.ptr, BigInt(nnRopRowsIn.len));
const nnRopRowsList = readCList(nnRopRowsOut);
const nnRopRowsRendered = [];
for (let index = 0; index < nnRopRowsList.len; index += 1) {
  const base = nnRopRowsList.ptr + index * 72;
  nnRopRowsRendered.push(showROPTinyAt(base));
  freeROPTinyAt(base);
}
const nnRopRowsEchoText = `${nnRopRowsList.len}:${nnRopRowsRendered.join(";")}`;
check(nnRopRowsEchoText === "2:ok:some:pair:cd,2;err:2,1,-4,0,0,0,0,0", `nested rop rows echo ${nnRopRowsEchoText}`);
console.log(`wasm_nested_rop_rows_echo=${nnRopRowsEchoText}`);
if (nnRopRowsList.ptr) e.octo_free(nnRopRowsList.ptr);
e.octo_free(nnRopRowsOut);
const nnRopRowsMakeOut = e.octo_alloc(16n);
e.wasm_nested_rop_rows_make(nnRopRowsMakeOut);
const nnRopRowsMakeList = readCList(nnRopRowsMakeOut);
const nnRopRowsMakeRendered = [];
for (let index = 0; index < nnRopRowsMakeList.len; index += 1) {
  const base = nnRopRowsMakeList.ptr + index * 72;
  nnRopRowsMakeRendered.push(showROPTinyAt(base));
  freeROPTinyAt(base);
}
const nnRopRowsMakeText = `${nnRopRowsMakeList.len}:${nnRopRowsMakeRendered.join(";")}`;
check(nnRopRowsMakeText === "2:ok:some:pair:kl,1;err:2,1,2,0,0,0,0,0", `nested rop rows make ${nnRopRowsMakeText}`);
console.log(`wasm_nested_rop_rows_make=${nnRopRowsMakeText}`);
if (nnRopRowsMakeList.ptr) e.octo_free(nnRopRowsMakeList.ptr);
e.octo_free(nnRopRowsMakeOut);

const nnRuRowsIn = allocQwordRows([[0, 0, 1, 0], [1, 0, 0, 0]], 4);
const nnRuRowsOut = e.octo_alloc(16n);
e.wasm_nested_ru_rows_echo(nnRuRowsOut, nnRuRowsIn.ptr, BigInt(nnRuRowsIn.len));
const nnRuRowsList = readCList(nnRuRowsOut);
const nnRuRowsRendered = [];
for (let index = 0; index < nnRuRowsList.len; index += 1) {
  nnRuRowsRendered.push(showResUnitAt(nnRuRowsList.ptr + index * 32));
}
const nnRuRowsEchoText = `${nnRuRowsList.len}:${nnRuRowsRendered.join(";")}`;
check(nnRuRowsEchoText === "2:ok:some:1;err:some:0", `nested ru rows echo ${nnRuRowsEchoText}`);
console.log(`wasm_nested_ru_rows_echo=${nnRuRowsEchoText}`);
if (nnRuRowsList.ptr) e.octo_free(nnRuRowsList.ptr);
e.octo_free(nnRuRowsOut);
const nnRuRowsMakeOut = e.octo_alloc(16n);
e.wasm_nested_ru_rows_make(nnRuRowsMakeOut);
const nnRuRowsMakeList = readCList(nnRuRowsMakeOut);
const nnRuRowsMakeRendered = [];
for (let index = 0; index < nnRuRowsMakeList.len; index += 1) {
  nnRuRowsMakeRendered.push(showResUnitAt(nnRuRowsMakeList.ptr + index * 32));
}
const nnRuRowsMakeText = `${nnRuRowsMakeList.len}:${nnRuRowsMakeRendered.join(";")}`;
check(nnRuRowsMakeText === "2:ok:some:1;err:some:0", `nested ru rows make ${nnRuRowsMakeText}`);
console.log(`wasm_nested_ru_rows_make=${nnRuRowsMakeText}`);
if (nnRuRowsMakeList.ptr) e.octo_free(nnRuRowsMakeList.ptr);
e.octo_free(nnRuRowsMakeOut);

// D433: nested enum-shaped Option/Result compositions over structs and tuples.
const nsOut = e.octo_alloc(64n);
function nsShowRopSmall(words) {
  if (words[0] === 0) return words[1] !== 0 ? "ok-none" : `ok-some:${words[2]}:${words[3]}`;
  return `err:${words[1]}:${words[2]}`;
}
function nsShowOO(words) {
  if (words[0] !== 0) return "none";
  if (words[1] !== 0) return "some-none";
  const ptr = words[3];
  const len = words[4];
  const text = len ? decoder.decode(new Uint8Array(e.memory.buffer, ptr, len)) : "";
  if (ptr) e.octo_free(ptr);
  return `some-some:${words[2]}:${text}`;
}
function nsShowAtup(words) {
  if (words[0] === 0) {
    if (words[1] !== 0) return "ok-none";
    const ptr = words[3];
    const len = words[4];
    const text = len ? decoder.decode(new Uint8Array(e.memory.buffer, ptr, len)) : "";
    if (ptr) e.octo_free(ptr);
    return `ok-some:${words[2]}:${text}`;
  }
  return `err:${words[1]}:${words[2]}`;
}
function nsShowDeep(words) {
  if (words[0] !== 0) return "none";
  if (words[1] === 0) {
    if (words[2] !== 0) return "some-ok-none";
    return `some-ok-some:${words[3]}:${words[4]}`;
  }
  if (words[2] !== 0) return "some-err-none";
  const ptr = words[4];
  const len = words[5];
  const text = len ? decoder.decode(new Uint8Array(e.memory.buffer, ptr, len)) : "";
  if (ptr) e.octo_free(ptr);
  return `some-err-some:${words[3]}:${text}`;
}
e.wasm_nested_struct_oo_make_some(nsOut);
const nsOoMakeSome = nsShowOO(readCWordsRow(nsOut, 5));
check(nsOoMakeSome === "some-some:7:ab", `nested struct oo make some ${nsOoMakeSome}`);
console.log(`wasm_nested_struct_oo_make_some=${nsOoMakeSome}`);
e.wasm_nested_struct_oo_make_nested_none(nsOut);
const nsOoMakeNestedNone = nsShowOO(readCWordsRow(nsOut, 5));
check(nsOoMakeNestedNone === "some-none", `nested struct oo make nested none ${nsOoMakeNestedNone}`);
console.log(`wasm_nested_struct_oo_make_nested_none=${nsOoMakeNestedNone}`);
e.wasm_nested_struct_oo_make_none(nsOut);
const nsOoMakeNone = nsShowOO(readCWordsRow(nsOut, 5));
check(nsOoMakeNone === "none", `nested struct oo make none ${nsOoMakeNone}`);
console.log(`wasm_nested_struct_oo_make_none=${nsOoMakeNone}`);
const nsOoText = allocString("hi");
e.wasm_nested_struct_oo_echo(nsOut, 0n, 0n, 3n, BigInt(nsOoText.ptr), BigInt(nsOoText.len));
const nsOoEchoSome = nsShowOO(readCWordsRow(nsOut, 5));
check(nsOoEchoSome === "some-some:3:hi", `nested struct oo echo some ${nsOoEchoSome}`);
console.log(`wasm_nested_struct_oo_echo_some=${nsOoEchoSome}`);
e.wasm_nested_struct_oo_echo(nsOut, 0n, 1n, 99n, 99n, 99n);
const nsOoEchoNestedNone = nsShowOO(readCWordsRow(nsOut, 5));
check(nsOoEchoNestedNone === "some-none", `nested struct oo echo nested none ${nsOoEchoNestedNone}`);
console.log(`wasm_nested_struct_oo_echo_nested_none=${nsOoEchoNestedNone}`);
e.wasm_nested_struct_oo_echo(nsOut, 1n, 99n, 99n, 99n, 99n);
const nsOoEchoNone = nsShowOO(readCWordsRow(nsOut, 5));
check(nsOoEchoNone === "none", `nested struct oo echo none ${nsOoEchoNone}`);
console.log(`wasm_nested_struct_oo_echo_none=${nsOoEchoNone}`);

e.wasm_nested_struct_rop_small_make_ok(nsOut);
const nsRopOk = nsShowRopSmall(readCWordsRow(nsOut, 4));
check(nsRopOk === "ok-some:5:1", `nested struct rop make ok ${nsRopOk}`);
console.log(`wasm_nested_struct_rop_small_make_ok=${nsRopOk}`);
e.wasm_nested_struct_rop_small_make_ok_none(nsOut);
const nsRopOkNone = nsShowRopSmall(readCWordsRow(nsOut, 4));
check(nsRopOkNone === "ok-none", `nested struct rop make ok none ${nsRopOkNone}`);
console.log(`wasm_nested_struct_rop_small_make_ok_none=${nsRopOkNone}`);
e.wasm_nested_struct_rop_small_make_err(nsOut);
const nsRopErr = nsShowRopSmall(readCWordsRow(nsOut, 4));
check(nsRopErr === "err:9:0", `nested struct rop make err ${nsRopErr}`);
console.log(`wasm_nested_struct_rop_small_make_err=${nsRopErr}`);
e.wasm_nested_struct_rop_small_echo(nsOut, 0n, 0n, 4n, 1n);
const nsRopEchoOk = nsShowRopSmall(readCWordsRow(nsOut, 4));
check(nsRopEchoOk === "ok-some:4:1", `nested struct rop echo ok ${nsRopEchoOk}`);
console.log(`wasm_nested_struct_rop_small_echo_ok=${nsRopEchoOk}`);
e.wasm_nested_struct_rop_small_echo(nsOut, 1n, 5n, 1n, 0n);
const nsRopEchoErr = nsShowRopSmall(readCWordsRow(nsOut, 4));
check(nsRopEchoErr === "err:5:1", `nested struct rop echo err ${nsRopEchoErr}`);
console.log(`wasm_nested_struct_rop_small_echo_err=${nsRopEchoErr}`);

e.wasm_nested_struct_atup_make_ok(nsOut);
const nsAtupOk = nsShowAtup(readCWordsRow(nsOut, 5));
check(nsAtupOk === "ok-some:3:cd", `nested struct atup make ok ${nsAtupOk}`);
console.log(`wasm_nested_struct_atup_make_ok=${nsAtupOk}`);
e.wasm_nested_struct_atup_make_err(nsOut);
const nsAtupErr = nsShowAtup(readCWordsRow(nsOut, 5));
check(nsAtupErr === "err:1:4", `nested struct atup make err ${nsAtupErr}`);
console.log(`wasm_nested_struct_atup_make_err=${nsAtupErr}`);
const nsAtupText = allocString("xy");
e.wasm_nested_struct_atup_echo(nsOut, 0n, 0n, 2n, BigInt(nsAtupText.ptr), BigInt(nsAtupText.len));
const nsAtupEchoOk = nsShowAtup(readCWordsRow(nsOut, 5));
check(nsAtupEchoOk === "ok-some:2:xy", `nested struct atup echo ok ${nsAtupEchoOk}`);
console.log(`wasm_nested_struct_atup_echo_ok=${nsAtupEchoOk}`);
e.wasm_nested_struct_atup_echo(nsOut, 1n, 1n, 7n, 0n, 0n);
const nsAtupEchoErr = nsShowAtup(readCWordsRow(nsOut, 5));
check(nsAtupEchoErr === "err:1:7", `nested struct atup echo err ${nsAtupEchoErr}`);
console.log(`wasm_nested_struct_atup_echo_err=${nsAtupEchoErr}`);

e.wasm_nested_struct_deep_make_ok(nsOut);
const nsDeepOk = nsShowDeep(readCWordsRow(nsOut, 6));
check(nsDeepOk === "some-ok-some:6:0", `nested struct deep make ok ${nsDeepOk}`);
console.log(`wasm_nested_struct_deep_make_ok=${nsDeepOk}`);
e.wasm_nested_struct_deep_make_err(nsOut);
const nsDeepErr = nsShowDeep(readCWordsRow(nsOut, 6));
check(nsDeepErr === "some-err-some:2:ef", `nested struct deep make err ${nsDeepErr}`);
console.log(`wasm_nested_struct_deep_make_err=${nsDeepErr}`);
e.wasm_nested_struct_deep_make_none(nsOut);
const nsDeepNone = nsShowDeep(readCWordsRow(nsOut, 6));
check(nsDeepNone === "none", `nested struct deep make none ${nsDeepNone}`);
console.log(`wasm_nested_struct_deep_make_none=${nsDeepNone}`);
e.wasm_nested_struct_deep_echo(nsOut, 0n, 0n, 0n, 8n, 1n, 0n);
const nsDeepEchoOk = nsShowDeep(readCWordsRow(nsOut, 6));
check(nsDeepEchoOk === "some-ok-some:8:1", `nested struct deep echo ok ${nsDeepEchoOk}`);
console.log(`wasm_nested_struct_deep_echo_ok=${nsDeepEchoOk}`);
e.wasm_nested_struct_deep_echo(nsOut, 0n, 0n, 1n, 0n, 0n, 0n);
const nsDeepEchoOkNone = nsShowDeep(readCWordsRow(nsOut, 6));
check(nsDeepEchoOkNone === "some-ok-none", `nested struct deep echo ok none ${nsDeepEchoOkNone}`);
console.log(`wasm_nested_struct_deep_echo_ok_none=${nsDeepEchoOkNone}`);
const nsDeepText = allocString("zz");
e.wasm_nested_struct_deep_echo(nsOut, 0n, 1n, 0n, 6n, BigInt(nsDeepText.ptr), BigInt(nsDeepText.len));
const nsDeepEchoErr = nsShowDeep(readCWordsRow(nsOut, 6));
check(nsDeepEchoErr === "some-err-some:6:zz", `nested struct deep echo err ${nsDeepEchoErr}`);
console.log(`wasm_nested_struct_deep_echo_err=${nsDeepEchoErr}`);
e.wasm_nested_struct_deep_echo(nsOut, 0n, 1n, 1n, 99n, 99n, 99n);
const nsDeepEchoErrNone = nsShowDeep(readCWordsRow(nsOut, 6));
check(nsDeepEchoErrNone === "some-err-none", `nested struct deep echo err none ${nsDeepEchoErrNone}`);
console.log(`wasm_nested_struct_deep_echo_err_none=${nsDeepEchoErrNone}`);
e.wasm_nested_struct_deep_echo(nsOut, 1n, 0n, 0n, 0n, 0n, 0n);
const nsDeepEchoNone = nsShowDeep(readCWordsRow(nsOut, 6));
check(nsDeepEchoNone === "none", `nested struct deep echo none ${nsDeepEchoNone}`);
console.log(`wasm_nested_struct_deep_echo_none=${nsDeepEchoNone}`);

const nsOoRowsText = allocString("ab");
const nsOoRowsIn = allocQwordRows(
  [
    [0, 0, 1, nsOoRowsText.ptr, nsOoRowsText.len],
    [0, 1, 0, 0, 0],
    [1, 0, 0, 0, 0],
  ],
  5,
);
const nsOoRowsOut = e.octo_alloc(16n);
e.wasm_nested_struct_oo_rows_echo(nsOoRowsOut, nsOoRowsIn.ptr, BigInt(nsOoRowsIn.len));
const nsOoRowsList = readCList(nsOoRowsOut);
const nsOoRowsRendered = [];
for (let index = 0; index < nsOoRowsList.len; index += 1) {
  const base = nsOoRowsList.ptr + index * 40;
  const words = Array.from({ length: 5 }, (_, w) => Number(dv().getBigInt64(base + w * 8, true)));
  nsOoRowsRendered.push(nsShowOO(words));
}
const nsOoRowsEchoText = `${nsOoRowsList.len}:${nsOoRowsRendered.join(";")}`;
check(nsOoRowsEchoText === "3:some-some:1:ab;some-none;none", `nested struct oo rows echo ${nsOoRowsEchoText}`);
console.log(`wasm_nested_struct_oo_rows_echo=${nsOoRowsEchoText}`);
if (nsOoRowsList.ptr) e.octo_free(nsOoRowsList.ptr);
e.octo_free(nsOoRowsOut);
const nsOoRowsMakeOut = e.octo_alloc(16n);
e.wasm_nested_struct_oo_rows_make(nsOoRowsMakeOut);
const nsOoRowsMakeList = readCList(nsOoRowsMakeOut);
const nsOoRowsMakeRendered = [];
for (let index = 0; index < nsOoRowsMakeList.len; index += 1) {
  const base = nsOoRowsMakeList.ptr + index * 40;
  const words = Array.from({ length: 5 }, (_, w) => Number(dv().getBigInt64(base + w * 8, true)));
  nsOoRowsMakeRendered.push(nsShowOO(words));
}
const nsOoRowsMakeText = `${nsOoRowsMakeList.len}:${nsOoRowsMakeRendered.join(";")}`;
check(nsOoRowsMakeText === "3:some-some:1:gh;some-none;none", `nested struct oo rows make ${nsOoRowsMakeText}`);
console.log(`wasm_nested_struct_oo_rows_make=${nsOoRowsMakeText}`);
if (nsOoRowsMakeList.ptr) e.octo_free(nsOoRowsMakeList.ptr);
e.octo_free(nsOoRowsMakeOut);

const nsRopRowsIn = allocQwordRows([[0, 0, 2, 1], [1, 6, 0, 0]], 4);
const nsRopRowsOut = e.octo_alloc(16n);
e.wasm_nested_struct_rop_rows_echo(nsRopRowsOut, nsRopRowsIn.ptr, BigInt(nsRopRowsIn.len));
const nsRopRowsList = readCList(nsRopRowsOut);
const nsRopRowsRendered = [];
for (let index = 0; index < nsRopRowsList.len; index += 1) {
  nsRopRowsRendered.push(nsShowRopSmall(readCWordsRow(nsRopRowsList.ptr + index * 32, 4)));
}
const nsRopRowsEchoText = `${nsRopRowsList.len}:${nsRopRowsRendered.join(";")}`;
check(nsRopRowsEchoText === "2:ok-some:2:1;err:6:0", `nested struct rop rows echo ${nsRopRowsEchoText}`);
console.log(`wasm_nested_struct_rop_rows_echo=${nsRopRowsEchoText}`);
if (nsRopRowsList.ptr) e.octo_free(nsRopRowsList.ptr);
e.octo_free(nsRopRowsOut);
const nsRopRowsMakeOut = e.octo_alloc(16n);
e.wasm_nested_struct_rop_rows_make(nsRopRowsMakeOut);
const nsRopRowsMakeList = readCList(nsRopRowsMakeOut);
const nsRopRowsMakeRendered = [];
for (let index = 0; index < nsRopRowsMakeList.len; index += 1) {
  nsRopRowsMakeRendered.push(nsShowRopSmall(readCWordsRow(nsRopRowsMakeList.ptr + index * 32, 4)));
}
const nsRopRowsMakeText = `${nsRopRowsMakeList.len}:${nsRopRowsMakeRendered.join(";")}`;
check(nsRopRowsMakeText === "2:ok-some:1:1;err:2:0", `nested struct rop rows make ${nsRopRowsMakeText}`);
console.log(`wasm_nested_struct_rop_rows_make=${nsRopRowsMakeText}`);
if (nsRopRowsMakeList.ptr) e.octo_free(nsRopRowsMakeList.ptr);
e.octo_free(nsRopRowsMakeOut);

const nsAtupRowsText = allocString("cd");
const nsAtupRowsIn = allocQwordRows(
  [
    [0, 0, 7, nsAtupRowsText.ptr, nsAtupRowsText.len],
    [1, 1, 4, 0, 0],
  ],
  5,
);
const nsAtupRowsOut = e.octo_alloc(16n);
e.wasm_nested_struct_atup_rows_echo(nsAtupRowsOut, nsAtupRowsIn.ptr, BigInt(nsAtupRowsIn.len));
const nsAtupRowsList = readCList(nsAtupRowsOut);
const nsAtupRowsRendered = [];
for (let index = 0; index < nsAtupRowsList.len; index += 1) {
  const base = nsAtupRowsList.ptr + index * 40;
  const words = Array.from({ length: 5 }, (_, w) => Number(dv().getBigInt64(base + w * 8, true)));
  nsAtupRowsRendered.push(nsShowAtup(words));
}
const nsAtupRowsEchoText = `${nsAtupRowsList.len}:${nsAtupRowsRendered.join(";")}`;
check(nsAtupRowsEchoText === "2:ok-some:7:cd;err:1:4", `nested struct atup rows echo ${nsAtupRowsEchoText}`);
console.log(`wasm_nested_struct_atup_rows_echo=${nsAtupRowsEchoText}`);
if (nsAtupRowsList.ptr) e.octo_free(nsAtupRowsList.ptr);
e.octo_free(nsAtupRowsOut);
const nsAtupRowsMakeOut = e.octo_alloc(16n);
e.wasm_nested_struct_atup_rows_make(nsAtupRowsMakeOut);
const nsAtupRowsMakeList = readCList(nsAtupRowsMakeOut);
const nsAtupRowsMakeRendered = [];
for (let index = 0; index < nsAtupRowsMakeList.len; index += 1) {
  const base = nsAtupRowsMakeList.ptr + index * 40;
  const words = Array.from({ length: 5 }, (_, w) => Number(dv().getBigInt64(base + w * 8, true)));
  nsAtupRowsMakeRendered.push(nsShowAtup(words));
}
const nsAtupRowsMakeText = `${nsAtupRowsMakeList.len}:${nsAtupRowsMakeRendered.join(";")}`;
check(nsAtupRowsMakeText === "2:ok-some:5:ij;err:0:6", `nested struct atup rows make ${nsAtupRowsMakeText}`);
console.log(`wasm_nested_struct_atup_rows_make=${nsAtupRowsMakeText}`);
if (nsAtupRowsMakeList.ptr) e.octo_free(nsAtupRowsMakeList.ptr);
e.octo_free(nsAtupRowsMakeOut);
// D434: nested enum-shaped Option/Result compositions over scalar vectors.
function nvShowOo(words) {
  if (words[0] !== 0) return "none";
  if (words[1] !== 0) return "some-none";
  return `some-some:${words[2]}:${words[3]}:${words[4]}:${words[5]}`;
}
function nvShowRop(words) {
  if (words[0] === 0) return words[1] !== 0 ? "ok-none" : `ok-some:${words[2]}`;
  return `err:${words[1]}:${words[2]}`;
}
function nvShowDeep(words) {
  if (words[0] !== 0) return "none";
  if (words[1] === 0) return `some-ok:${words[2]}:${words[3]}:${words[4]}:${words[5]}`;
  return `some-err:${words[2]}:${words[3]}`;
}
function nvShowAff(words) {
  if (words[0] === 0) {
    if (words[1] !== 0) return "ok-none";
    return `ok-some:${words[2]}:${words[3]}:${words[4]}:${words[5]}`;
  }
  const ptr = words[2];
  const len = words[3];
  const text = len ? decoder.decode(new Uint8Array(e.memory.buffer, ptr, len)) : "";
  if (ptr) e.octo_free(ptr);
  return `err:${words[1]}:${text}`;
}
e.wasm_nested_vec_oo_make_some(nsOut);
const nvOoMakeSome = nvShowOo(readCWordsRow(nsOut, 6));
check(nvOoMakeSome === "some-some:1:2:3:4", `nested vec oo make some ${nvOoMakeSome}`);
console.log(`wasm_nested_vec_oo_make_some=${nvOoMakeSome}`);
e.wasm_nested_vec_oo_make_nested_none(nsOut);
const nvOoMakeNestedNone = nvShowOo(readCWordsRow(nsOut, 6));
check(nvOoMakeNestedNone === "some-none", `nested vec oo make nested none ${nvOoMakeNestedNone}`);
console.log(`wasm_nested_vec_oo_make_nested_none=${nvOoMakeNestedNone}`);
e.wasm_nested_vec_oo_make_none(nsOut);
const nvOoMakeNone = nvShowOo(readCWordsRow(nsOut, 6));
check(nvOoMakeNone === "none", `nested vec oo make none ${nvOoMakeNone}`);
console.log(`wasm_nested_vec_oo_make_none=${nvOoMakeNone}`);
e.wasm_nested_vec_oo_echo(nsOut, 0n, 0n, 9n, 8n, 7n, 6n);
const nvOoEchoSome = nvShowOo(readCWordsRow(nsOut, 6));
check(nvOoEchoSome === "some-some:9:8:7:6", `nested vec oo echo some ${nvOoEchoSome}`);
console.log(`wasm_nested_vec_oo_echo_some=${nvOoEchoSome}`);
e.wasm_nested_vec_oo_echo(nsOut, 0n, 1n, 0n, 0n, 0n, 0n);
const nvOoEchoNestedNone = nvShowOo(readCWordsRow(nsOut, 6));
check(nvOoEchoNestedNone === "some-none", `nested vec oo echo nested none ${nvOoEchoNestedNone}`);
console.log(`wasm_nested_vec_oo_echo_nested_none=${nvOoEchoNestedNone}`);
e.wasm_nested_vec_oo_echo(nsOut, 1n, 0n, 0n, 0n, 0n, 0n);
const nvOoEchoNone = nvShowOo(readCWordsRow(nsOut, 6));
check(nvOoEchoNone === "none", `nested vec oo echo none ${nvOoEchoNone}`);
console.log(`wasm_nested_vec_oo_echo_none=${nvOoEchoNone}`);

e.wasm_nested_vec_rop_make_ok(nsOut);
const nvRopOk = nvShowRop(readCWordsRow(nsOut, 4));
check(nvRopOk === "ok-some:1", `nested vec rop make ok ${nvRopOk}`);
console.log(`wasm_nested_vec_rop_make_ok=${nvRopOk}`);
e.wasm_nested_vec_rop_make_ok_none(nsOut);
const nvRopOkNone = nvShowRop(readCWordsRow(nsOut, 4));
check(nvRopOkNone === "ok-none", `nested vec rop make ok none ${nvRopOkNone}`);
console.log(`wasm_nested_vec_rop_make_ok_none=${nvRopOkNone}`);
e.wasm_nested_vec_rop_make_err(nsOut);
const nvRopErr = nvShowRop(readCWordsRow(nsOut, 4));
check(nvRopErr === "err:9:0", `nested vec rop make err ${nvRopErr}`);
console.log(`wasm_nested_vec_rop_make_err=${nvRopErr}`);
e.wasm_nested_vec_rop_echo(nsOut, 0n, 0n, 3n, 0n);
const nvRopEchoOk = nvShowRop(readCWordsRow(nsOut, 4));
check(nvRopEchoOk === "ok-some:1", `nested vec rop echo ok ${nvRopEchoOk}`);
console.log(`wasm_nested_vec_rop_echo_ok=${nvRopEchoOk}`);
e.wasm_nested_vec_rop_echo(nsOut, 0n, 1n, 0n, 0n);
const nvRopEchoOkNone = nvShowRop(readCWordsRow(nsOut, 4));
check(nvRopEchoOkNone === "ok-none", `nested vec rop echo ok none ${nvRopEchoOkNone}`);
console.log(`wasm_nested_vec_rop_echo_ok_none=${nvRopEchoOkNone}`);
e.wasm_nested_vec_rop_echo(nsOut, 1n, 5n, 0n, 0n);
const nvRopEchoErr = nvShowRop(readCWordsRow(nsOut, 4));
check(nvRopEchoErr === "err:5:0", `nested vec rop echo err ${nvRopEchoErr}`);
console.log(`wasm_nested_vec_rop_echo_err=${nvRopEchoErr}`);
e.wasm_nested_vec_rop_echo(nsOut, 1n, 5n, 4n, 0n);
const nvRopEchoErrNorm = nvShowRop(readCWordsRow(nsOut, 4));
check(nvRopEchoErrNorm === "err:5:1", `nested vec rop echo err norm ${nvRopEchoErrNorm}`);
console.log(`wasm_nested_vec_rop_echo_err_norm=${nvRopEchoErrNorm}`);

e.wasm_nested_vec_deep_make_ok(nsOut);
const nvDeepOk = nvShowDeep(readCWordsRow(nsOut, 6));
check(nvDeepOk === "some-ok:5:6:7:8", `nested vec deep make ok ${nvDeepOk}`);
console.log(`wasm_nested_vec_deep_make_ok=${nvDeepOk}`);
e.wasm_nested_vec_deep_make_err(nsOut);
const nvDeepErr = nvShowDeep(readCWordsRow(nsOut, 6));
check(nvDeepErr === "some-err:1:0", `nested vec deep make err ${nvDeepErr}`);
console.log(`wasm_nested_vec_deep_make_err=${nvDeepErr}`);
e.wasm_nested_vec_deep_make_none(nsOut);
const nvDeepNone = nvShowDeep(readCWordsRow(nsOut, 6));
check(nvDeepNone === "none", `nested vec deep make none ${nvDeepNone}`);
console.log(`wasm_nested_vec_deep_make_none=${nvDeepNone}`);
e.wasm_nested_vec_deep_echo(nsOut, 0n, 0n, 9n, 8n, 7n, 6n);
const nvDeepEchoOk = nvShowDeep(readCWordsRow(nsOut, 6));
check(nvDeepEchoOk === "some-ok:9:8:7:6", `nested vec deep echo ok ${nvDeepEchoOk}`);
console.log(`wasm_nested_vec_deep_echo_ok=${nvDeepEchoOk}`);
e.wasm_nested_vec_deep_echo(nsOut, 0n, 1n, 1n, 0n, 0n, 0n);
const nvDeepEchoErr = nvShowDeep(readCWordsRow(nsOut, 6));
check(nvDeepEchoErr === "some-err:1:0", `nested vec deep echo err ${nvDeepEchoErr}`);
console.log(`wasm_nested_vec_deep_echo_err=${nvDeepEchoErr}`);
e.wasm_nested_vec_deep_echo(nsOut, 0n, 1n, 6n, 4n, 0n, 0n);
const nvDeepEchoErrNorm = nvShowDeep(readCWordsRow(nsOut, 6));
check(nvDeepEchoErrNorm === "some-err:1:1", `nested vec deep echo err norm ${nvDeepEchoErrNorm}`);
console.log(`wasm_nested_vec_deep_echo_err_norm=${nvDeepEchoErrNorm}`);
e.wasm_nested_vec_deep_echo(nsOut, 1n, 0n, 0n, 0n, 0n, 0n);
const nvDeepEchoNone = nvShowDeep(readCWordsRow(nsOut, 6));
check(nvDeepEchoNone === "none", `nested vec deep echo none ${nvDeepEchoNone}`);
console.log(`wasm_nested_vec_deep_echo_none=${nvDeepEchoNone}`);

e.wasm_nested_vec_aff_make_ok(nsOut);
const nvAffOk = nvShowAff(readCWordsRow(nsOut, 6));
check(nvAffOk === "ok-some:1:2:3:4", `nested vec aff make ok ${nvAffOk}`);
console.log(`wasm_nested_vec_aff_make_ok=${nvAffOk}`);
e.wasm_nested_vec_aff_make_err(nsOut);
const nvAffErr = nvShowAff(readCWordsRow(nsOut, 6));
check(nvAffErr === "err:3:ef", `nested vec aff make err ${nvAffErr}`);
console.log(`wasm_nested_vec_aff_make_err=${nvAffErr}`);
e.wasm_nested_vec_aff_echo(nsOut, 0n, 0n, 9n, 8n, 7n, 6n);
const nvAffEchoOk = nvShowAff(readCWordsRow(nsOut, 6));
check(nvAffEchoOk === "ok-some:9:8:7:6", `nested vec aff echo ok ${nvAffEchoOk}`);
console.log(`wasm_nested_vec_aff_echo_ok=${nvAffEchoOk}`);
e.wasm_nested_vec_aff_echo(nsOut, 0n, 1n, 0n, 0n, 0n, 0n);
const nvAffEchoOkNone = nvShowAff(readCWordsRow(nsOut, 6));
check(nvAffEchoOkNone === "ok-none", `nested vec aff echo ok none ${nvAffEchoOkNone}`);
console.log(`wasm_nested_vec_aff_echo_ok_none=${nvAffEchoOkNone}`);
const nvAffText = allocString("zz");
e.wasm_nested_vec_aff_echo(nsOut, 1n, 3n, BigInt(nvAffText.ptr), BigInt(nvAffText.len), 0n, 0n);
const nvAffEchoErr = nvShowAff(readCWordsRow(nsOut, 6));
check(nvAffEchoErr === "err:3:zz", `nested vec aff echo err ${nvAffEchoErr}`);
console.log(`wasm_nested_vec_aff_echo_err=${nvAffEchoErr}`);

const nvOoRowsIn = allocQwordRows(
  [
    [0, 0, 1, 2, 3, 4],
    [0, 1, 0, 0, 0, 0],
    [1, 0, 0, 0, 0, 0],
  ],
  6,
);
const nvOoRowsOut = e.octo_alloc(16n);
e.wasm_nested_vec_oo_rows_echo(nvOoRowsOut, nvOoRowsIn.ptr, BigInt(nvOoRowsIn.len));
const nvOoRowsList = readCList(nvOoRowsOut);
const nvOoRowsRendered = [];
for (let index = 0; index < nvOoRowsList.len; index += 1) {
  nvOoRowsRendered.push(nvShowOo(readCWordsRow(nvOoRowsList.ptr + index * 48, 6)));
}
const nvOoRowsEchoText = `${nvOoRowsList.len}:${nvOoRowsRendered.join(";")}`;
check(nvOoRowsEchoText === "3:some-some:1:2:3:4;some-none;none", `nested vec oo rows echo ${nvOoRowsEchoText}`);
console.log(`wasm_nested_vec_oo_rows_echo=${nvOoRowsEchoText}`);
if (nvOoRowsList.ptr) e.octo_free(nvOoRowsList.ptr);
e.octo_free(nvOoRowsOut);
const nvOoRowsMakeOut = e.octo_alloc(16n);
e.wasm_nested_vec_oo_rows_make(nvOoRowsMakeOut);
const nvOoRowsMakeList = readCList(nvOoRowsMakeOut);
const nvOoRowsMakeRendered = [];
for (let index = 0; index < nvOoRowsMakeList.len; index += 1) {
  nvOoRowsMakeRendered.push(nvShowOo(readCWordsRow(nvOoRowsMakeList.ptr + index * 48, 6)));
}
const nvOoRowsMakeText = `${nvOoRowsMakeList.len}:${nvOoRowsMakeRendered.join(";")}`;
check(nvOoRowsMakeText === "3:some-some:1:2:3:4;some-none;none", `nested vec oo rows make ${nvOoRowsMakeText}`);
console.log(`wasm_nested_vec_oo_rows_make=${nvOoRowsMakeText}`);
if (nvOoRowsMakeList.ptr) e.octo_free(nvOoRowsMakeList.ptr);
e.octo_free(nvOoRowsMakeOut);

const nvRopRowsIn = allocQwordRows([[0, 0, 2, 0], [0, 1, 0, 0], [1, 3, 0, 0]], 4);
const nvRopRowsOut = e.octo_alloc(16n);
e.wasm_nested_vec_rop_rows_echo(nvRopRowsOut, nvRopRowsIn.ptr, BigInt(nvRopRowsIn.len));
const nvRopRowsList = readCList(nvRopRowsOut);
const nvRopRowsRendered = [];
for (let index = 0; index < nvRopRowsList.len; index += 1) {
  nvRopRowsRendered.push(nvShowRop(readCWordsRow(nvRopRowsList.ptr + index * 32, 4)));
}
const nvRopRowsEchoText = `${nvRopRowsList.len}:${nvRopRowsRendered.join(";")}`;
check(nvRopRowsEchoText === "3:ok-some:1;ok-none;err:3:0", `nested vec rop rows echo ${nvRopRowsEchoText}`);
console.log(`wasm_nested_vec_rop_rows_echo=${nvRopRowsEchoText}`);
if (nvRopRowsList.ptr) e.octo_free(nvRopRowsList.ptr);
e.octo_free(nvRopRowsOut);
const nvRopRowsMakeOut = e.octo_alloc(16n);
e.wasm_nested_vec_rop_rows_make(nvRopRowsMakeOut);
const nvRopRowsMakeList = readCList(nvRopRowsMakeOut);
const nvRopRowsMakeRendered = [];
for (let index = 0; index < nvRopRowsMakeList.len; index += 1) {
  nvRopRowsMakeRendered.push(nvShowRop(readCWordsRow(nvRopRowsMakeList.ptr + index * 32, 4)));
}
const nvRopRowsMakeText = `${nvRopRowsMakeList.len}:${nvRopRowsMakeRendered.join(";")}`;
check(nvRopRowsMakeText === "3:ok-some:0;ok-none;err:2:0", `nested vec rop rows make ${nvRopRowsMakeText}`);
console.log(`wasm_nested_vec_rop_rows_make=${nvRopRowsMakeText}`);
if (nvRopRowsMakeList.ptr) e.octo_free(nvRopRowsMakeList.ptr);
e.octo_free(nvRopRowsMakeOut);

// D435: scalar user structs with nested scalar struct, tuple, and vector fields.
function dsShow(words) {
  return words.join(",");
}
function dsReadRows(list, words) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(dsShow(readCWordsRow(list.ptr + index * words * 8, words)));
  }
  return `${list.len}:${rows.join(";")}`;
}
const dsOut = e.octo_alloc(80n);
e.wasm_struct_nested_make(dsOut);
const dsMake = dsShow(readCWordsRow(dsOut, 7));
check(dsMake === "7,1,1,2,3,0,9", `struct nested make ${dsMake}`);
console.log(`wasm_struct_nested_make=${dsMake}`);
e.wasm_struct_nested_echo(dsOut, 1n, 1n, 2n, 3n, 4n, 9n, 5n);
const dsEcho = dsShow(readCWordsRow(dsOut, 7));
check(dsEcho === "1,1,2,3,4,1,5", `struct nested echo ${dsEcho}`);
console.log(`wasm_struct_nested_echo=${dsEcho}`);
const dsSum = Number(e.wasm_struct_nested_sum(1n, 1n, 2n, 3n, 4n, 1n, 5n));
check(dsSum === 125, `struct nested sum ${dsSum}`);
console.log(`wasm_struct_nested_sum=${dsSum}`);
e.wasm_struct_nested_opt_make(dsOut);
const dsOptMake = dsShow(readCWordsRow(dsOut, 8));
check(dsOptMake === "0,7,1,1,2,3,0,9", `struct nested opt make ${dsOptMake}`);
console.log(`wasm_struct_nested_opt_make=${dsOptMake}`);
e.wasm_struct_nested_opt_none(dsOut);
const dsOptNone = dsShow(readCWordsRow(dsOut, 8));
check(dsOptNone === "1,0,0,0,0,0,0,0", `struct nested opt none ${dsOptNone}`);
console.log(`wasm_struct_nested_opt_none=${dsOptNone}`);
e.wasm_struct_nested_opt_echo(dsOut, 0n, 1n, 1n, 2n, 3n, 4n, 1n, 5n);
const dsOptEcho = dsShow(readCWordsRow(dsOut, 8));
check(dsOptEcho === "0,1,1,2,3,4,1,5", `struct nested opt echo ${dsOptEcho}`);
console.log(`wasm_struct_nested_opt_echo=${dsOptEcho}`);
const dsRowsIn = allocQwordRows([[1, 1, 2, 3, 4, 0, 5], [6, 0, 7, 8, 9, 1, 10]], 7);
const dsRowsOut = e.octo_alloc(16n);
e.wasm_struct_nested_rows_echo(dsRowsOut, dsRowsIn.ptr, BigInt(dsRowsIn.len));
const dsRowsEchoList = readCList(dsRowsOut);
const dsRowsEcho = dsReadRows(dsRowsEchoList, 7);
check(dsRowsEcho === "2:1,1,2,3,4,0,5;6,0,7,8,9,1,10", `struct nested rows echo ${dsRowsEcho}`);
console.log(`wasm_struct_nested_rows_echo=${dsRowsEcho}`);
if (dsRowsEchoList.ptr) e.octo_free(dsRowsEchoList.ptr);
e.octo_free(dsRowsOut);
const dsRowsMakeOut = e.octo_alloc(16n);
e.wasm_struct_nested_rows_make(dsRowsMakeOut);
const dsRowsMakeList = readCList(dsRowsMakeOut);
const dsRowsMake = dsReadRows(dsRowsMakeList, 7);
check(dsRowsMake === "2:1,1,2,3,4,0,5;6,0,7,8,9,1,10", `struct nested rows make ${dsRowsMake}`);
console.log(`wasm_struct_nested_rows_make=${dsRowsMake}`);
if (dsRowsMakeList.ptr) e.octo_free(dsRowsMakeList.ptr);
e.octo_free(dsRowsMakeOut);
e.wasm_struct_nested_one_make(dsOut);
const dsOneMake = dsShow(readCWordsRow(dsOut, 2));
check(dsOneMake === "42,0", `struct nested one make ${dsOneMake}`);
console.log(`wasm_struct_nested_one_make=${dsOneMake}`);
e.wasm_struct_nested_one_echo(dsOut, 9n, 7n);
const dsOneEcho = dsShow(readCWordsRow(dsOut, 2));
check(dsOneEcho === "9,0", `struct nested one echo ${dsOneEcho}`);
console.log(`wasm_struct_nested_one_echo=${dsOneEcho}`);
e.wasm_struct_nested_one_opt_echo(dsOut, 0n, 8n, 2n);
const dsOneOpt = dsShow(readCWordsRow(dsOut, 3));
check(dsOneOpt === "0,8,0", `struct nested one opt ${dsOneOpt}`);
console.log(`wasm_struct_nested_one_opt_echo=${dsOneOpt}`);
e.wasm_struct_nested_two_make(dsOut);
const dsTwoMake = dsShow(readCWordsRow(dsOut, 3));
check(dsTwoMake === "5,6,1", `struct nested two make ${dsTwoMake}`);
console.log(`wasm_struct_nested_two_make=${dsTwoMake}`);
e.wasm_struct_nested_two_echo(dsOut, 4n, 9n, 1n);
const dsTwoEcho = dsShow(readCWordsRow(dsOut, 3));
check(dsTwoEcho === "4,9,1", `struct nested two echo ${dsTwoEcho}`);
console.log(`wasm_struct_nested_two_echo=${dsTwoEcho}`);
e.wasm_struct_nested_bools_echo(dsOut, 1n, 1n);
const dsBoolsEcho = dsShow(readCWordsRow(dsOut, 2));
check(dsBoolsEcho === "1,1", `struct nested bools echo ${dsBoolsEcho}`);
console.log(`wasm_struct_nested_bools_echo=${dsBoolsEcho}`);
e.wasm_struct_nested_bools_opt_echo(dsOut, 0n, 1n, 1n);
const dsBoolsOpt = dsShow(readCWordsRow(dsOut, 3));
check(dsBoolsOpt === "0,1,1", `struct nested bools opt ${dsBoolsOpt}`);
console.log(`wasm_struct_nested_bools_opt_echo=${dsBoolsOpt}`);
const dsBoolsRowsIn = allocQwordRows([[1, 1], [0, 1]], 2);
const dsBoolsRowsOut = e.octo_alloc(16n);
e.wasm_struct_nested_bools_rows_echo(dsBoolsRowsOut, dsBoolsRowsIn.ptr, BigInt(dsBoolsRowsIn.len));
const dsBoolsRowsList = readCList(dsBoolsRowsOut);
const dsBoolsRows = dsReadRows(dsBoolsRowsList, 2);
check(dsBoolsRows === "2:1,1;0,1", `struct nested bools rows ${dsBoolsRows}`);
console.log(`wasm_struct_nested_bools_rows_echo=${dsBoolsRows}`);
if (dsBoolsRowsList.ptr) e.octo_free(dsBoolsRowsList.ptr);
e.octo_free(dsBoolsRowsOut);
e.octo_free(dsOut);

// D436: scalar user enums with nested scalar struct, tuple, and vector fields.
const enOut = e.octo_alloc(96n);
e.wasm_enum_nested_make_big(enOut);
const enMakeBig = dsShow(readCWordsRow(enOut, 8));
check(enMakeBig === "5,7,1,1,2,3,0,1", `enum nested make big ${enMakeBig}`);
console.log(`wasm_enum_nested_make_big=${enMakeBig}`);
e.wasm_enum_nested_make_flat(enOut);
const enMakeFlat = dsShow(readCWordsRow(enOut, 8));
check(enMakeFlat === "1,5,1,0,0,0,0,0", `enum nested make flat ${enMakeFlat}`);
console.log(`wasm_enum_nested_make_flat=${enMakeFlat}`);
e.wasm_enum_nested_echo(enOut, 5n, 7n, 1n, 1n, 2n, 3n, 0n, 0n);
const enEcho = dsShow(readCWordsRow(enOut, 8));
check(enEcho === "5,7,1,1,2,3,0,0", `enum nested echo ${enEcho}`);
console.log(`wasm_enum_nested_echo=${enEcho}`);
const enDescEmpty = Number(e.wasm_enum_nested_desc(0n, 0n, 0n, 0n, 0n, 0n, 0n, 0n));
check(enDescEmpty === 0, `enum nested desc empty ${enDescEmpty}`);
console.log(`wasm_enum_nested_desc_empty=${enDescEmpty}`);
const enDescFlat = Number(e.wasm_enum_nested_desc(1n, 5n, 1n, 0n, 0n, 0n, 0n, 0n));
check(enDescFlat === 6, `enum nested desc flat ${enDescFlat}`);
console.log(`wasm_enum_nested_desc_flat=${enDescFlat}`);
const enDescNested = Number(e.wasm_enum_nested_desc(2n, 4n, 1n, 9n, 0n, 0n, 0n, 0n));
check(enDescNested === 113, `enum nested desc nested ${enDescNested}`);
console.log(`wasm_enum_nested_desc_nested=${enDescNested}`);
const enDescTup = Number(e.wasm_enum_nested_desc(3n, 2n, 1n, 4n, 0n, 0n, 0n, 0n));
check(enDescTup === 16, `enum nested desc tup ${enDescTup}`);
console.log(`wasm_enum_nested_desc_tup=${enDescTup}`);
const enDescVec = Number(e.wasm_enum_nested_desc(4n, 0n, 1n, 0n, 0n, 0n, 0n, 0n));
check(enDescVec === 2, `enum nested desc vec ${enDescVec}`);
console.log(`wasm_enum_nested_desc_vec=${enDescVec}`);
const enDescBig = Number(e.wasm_enum_nested_desc(5n, 7n, 1n, 1n, 2n, 3n, 0n, 1n));
check(enDescBig === 113, `enum nested desc big ${enDescBig}`);
console.log(`wasm_enum_nested_desc_big=${enDescBig}`);
e.wasm_enum_nested_opt_make_some(enOut);
const enOptSome = dsShow(readCWordsRow(enOut, 9));
check(enOptSome === "0,5,7,1,1,2,3,0,1", `enum nested opt some ${enOptSome}`);
console.log(`wasm_enum_nested_opt_make_some=${enOptSome}`);
e.wasm_enum_nested_opt_make_none(enOut);
const enOptNone = dsShow(readCWordsRow(enOut, 9));
check(enOptNone === "1,0,0,0,0,0,0,0,0", `enum nested opt none ${enOptNone}`);
console.log(`wasm_enum_nested_opt_make_none=${enOptNone}`);
e.wasm_enum_nested_opt_echo(enOut, 0n, 5n, 7n, 1n, 1n, 2n, 3n, 0n, 1n);
const enOptEcho = dsShow(readCWordsRow(enOut, 9));
check(enOptEcho === "0,5,7,1,1,2,3,0,1", `enum nested opt echo ${enOptEcho}`);
console.log(`wasm_enum_nested_opt_echo=${enOptEcho}`);
const enRowsIn = allocQwordRows([[1, 5, 1, 0, 0, 0, 0, 0], [5, 2, 0, 3, 4, 5, 0, 0]], 8);
const enRowsOut = e.octo_alloc(16n);
e.wasm_enum_nested_rows_echo(enRowsOut, enRowsIn.ptr, BigInt(enRowsIn.len));
const enRowsEchoList = readCList(enRowsOut);
const enRowsEcho = dsReadRows(enRowsEchoList, 8);
check(enRowsEcho === "2:1,5,1,0,0,0,0,0;5,2,0,3,4,5,0,0", `enum nested rows echo ${enRowsEcho}`);
console.log(`wasm_enum_nested_rows_echo=${enRowsEcho}`);
if (enRowsEchoList.ptr) e.octo_free(enRowsEchoList.ptr);
e.octo_free(enRowsOut);
const enRowsMakeOut = e.octo_alloc(16n);
e.wasm_enum_nested_rows_make(enRowsMakeOut);
const enRowsMakeList = readCList(enRowsMakeOut);
const enRowsMake = dsReadRows(enRowsMakeList, 8);
check(enRowsMake === "2:1,1,1,0,0,0,0,0;5,2,0,3,4,5,0,1", `enum nested rows make ${enRowsMake}`);
console.log(`wasm_enum_nested_rows_make=${enRowsMake}`);
if (enRowsMakeList.ptr) e.octo_free(enRowsMakeList.ptr);
e.octo_free(enRowsMakeOut);
const enOptRowsIn = allocQwordRows([[0, 1, 5, 1, 0, 0, 0, 0, 0], [1, 0, 0, 0, 0, 0, 0, 0, 0], [0, 2, 4, 1, 9, 0, 0, 0, 0]], 9);
const enOptRowsOut = e.octo_alloc(16n);
e.wasm_enum_nested_opt_rows_echo(enOptRowsOut, enOptRowsIn.ptr, BigInt(enOptRowsIn.len));
const enOptRowsList = readCList(enOptRowsOut);
const enOptRowsEcho = dsReadRows(enOptRowsList, 9);
check(enOptRowsEcho === "3:0,1,5,1,0,0,0,0,0;1,0,0,0,0,0,0,0,0;0,2,4,1,9,0,0,0,0", `enum nested opt rows echo ${enOptRowsEcho}`);
console.log(`wasm_enum_nested_opt_rows_echo=${enOptRowsEcho}`);
if (enOptRowsList.ptr) e.octo_free(enOptRowsList.ptr);
e.octo_free(enOptRowsOut);
e.wasm_enum_nested_narrow_make(enOut);
const enNarrowMake = dsShow(readCWordsRow(enOut, 2));
check(enNarrowMake === "1,1", `enum nested narrow make ${enNarrowMake}`);
console.log(`wasm_enum_nested_narrow_make=${enNarrowMake}`);
e.wasm_enum_nested_narrow_echo(enOut, 5n, 5n);
const enNarrowEcho = dsShow(readCWordsRow(enOut, 2));
check(enNarrowEcho === "1,1", `enum nested narrow echo ${enNarrowEcho}`);
console.log(`wasm_enum_nested_narrow_echo=${enNarrowEcho}`);
e.octo_free(enOut);

// D437: affine user enums with nested scalar struct/tuple/vector fields.
function readAffEnumAt(base) {
  const w = readCWordsRow(base, 10);
  const str = (ptr, len) =>
    len ? decoder.decode(new Uint8Array(e.memory.buffer, ptr, len)) : "";
  const tag = w[0];
  if (tag === 0) return { tag, text: "", ptrs: [] };
  if (tag === 1) return { tag, text: str(w[1], w[2]), ptrs: [w[1]] };
  if (tag === 2) {
    return { tag, a: w[1], b: w[2], text: str(w[3], w[4]), ptrs: [w[3]] };
  }
  if (tag === 3) {
    return { tag, a: w[1], b: w[2], text: str(w[3], w[4]), ptrs: [w[3]] };
  }
  if (tag === 4) {
    return {
      tag,
      a: w[1],
      b: w[2],
      c: w[3],
      text: str(w[4], w[5]),
      ptrs: [w[4]],
    };
  }
  if (tag === 5) {
    return { tag, a: w[1], b: w[2], text: str(w[3], w[4]), ptrs: [w[3]] };
  }
  return {
    tag,
    a: w[1],
    b: w[2],
    c: w[3],
    d: w[4],
    e: w[5],
    f: w[6],
    text: str(w[7], w[8]),
    g: w[9],
    ptrs: [w[7]],
  };
}
function showAffEnum(row) {
  if (row.tag === 0) return "empty";
  if (row.tag === 1) return `text:${row.text}`;
  if (row.tag === 2) return `flat:${row.a},${row.b},${row.text}`;
  if (row.tag === 3) return `nested:${row.a},${row.b},${row.text}`;
  if (row.tag === 4) return `tup:${row.a},${row.b},${row.c},${row.text}`;
  if (row.tag === 5) return `vec:${row.a},${row.b},${row.text}`;
  return `big:${row.a},${row.b},${row.c},${row.d},${row.e},${row.f},${row.text},${row.g}`;
}
function freeAffEnum(row) {
  for (const ptr of row.ptrs) {
    if (ptr) e.octo_free(ptr);
  }
}
function showAffOptAt(base) {
  const w = readCWordsRow(base, 11);
  if (w[0] === 0) {
    const row = readAffEnumAt(base + 8);
    const text = `some:${showAffEnum(row)}`;
    freeAffEnum(row);
    return text;
  }
  return `none:${w.slice(1).join(",")}`;
}
function showAffResAt(base) {
  const w = readCWordsRow(base, 11);
  const row = readAffEnumAt(base + 8);
  const text = `${w[0] === 0 ? "ok" : "err"}:${showAffEnum(row)}`;
  freeAffEnum(row);
  return text;
}
function showAffRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const row = readAffEnumAt(list.ptr + index * 80);
    rows.push(showAffEnum(row));
    freeAffEnum(row);
  }
  return `${list.len}:${rows.join(";")}`;
}
function showAffOptRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(showAffOptAt(list.ptr + index * 88));
  }
  return `${list.len}:${rows.join(";")}`;
}
const aaOut = e.octo_alloc(128n);
e.wasm_aff_enum_nested_make_big(aaOut);
const aaBigRow = readAffEnumAt(aaOut);
const aaBig = showAffEnum(aaBigRow);
check(aaBig === "big:7,1,1,2,3,0,bg,1", `aff enum nested make big ${aaBig}`);
console.log(`wasm_aff_enum_nested_make_big=${aaBig}`);
freeAffEnum(aaBigRow);
e.wasm_aff_enum_nested_make_flat(aaOut);
const aaFlatRow = readAffEnumAt(aaOut);
const aaFlat = showAffEnum(aaFlatRow);
check(aaFlat === "flat:5,1,fl", `aff enum nested make flat ${aaFlat}`);
console.log(`wasm_aff_enum_nested_make_flat=${aaFlat}`);
freeAffEnum(aaFlatRow);
const aaEchoText = allocString("ec");
e.wasm_aff_enum_nested_echo(
  aaOut,
  6n,
  1n,
  5n,
  2n,
  3n,
  4n,
  1n,
  BigInt(aaEchoText.ptr),
  BigInt(aaEchoText.len),
  3n,
);
const aaEchoRow = readAffEnumAt(aaOut);
const aaEcho = showAffEnum(aaEchoRow);
check(aaEcho === "big:1,1,2,3,4,1,ec,1", `aff enum nested echo ${aaEcho}`);
console.log(`wasm_aff_enum_nested_echo=${aaEcho}`);
freeAffEnum(aaEchoRow);
const aaDescEmpty = Number(e.wasm_aff_enum_nested_desc(0n, 0n, 0n, 0n, 0n, 0n, 0n, 0n, 0n, 0n));
check(aaDescEmpty === 0, `aff enum nested desc empty ${aaDescEmpty}`);
console.log(`wasm_aff_enum_nested_desc_empty=${aaDescEmpty}`);
for (const [label, args, expected] of [
  ["text", [1n, 0n, 0n, 0n, 0n, 0n, 0n, 0n, 0n, 0n], null],
  ["flat", [2n, 5n, 1n, 0n, 0n, 0n, 0n, 0n, 0n, 0n], null],
]) {
  const s = allocString("tx");
  const rowArgs = args.slice();
  if (label === "text") {
    rowArgs[1] = BigInt(s.ptr);
    rowArgs[2] = BigInt(s.len);
  } else {
    rowArgs[3] = BigInt(s.ptr);
    rowArgs[4] = BigInt(s.len);
  }
  const got = Number(e.wasm_aff_enum_nested_desc(...rowArgs));
  const want = expected ?? (label === "text" ? 2 : 17);
  check(got === want, `aff enum nested desc ${label} ${got}`);
  console.log(`wasm_aff_enum_nested_desc_${label}=${got}`);
}
{
  const s = allocString("ne");
  const got = Number(e.wasm_aff_enum_nested_desc(3n, 4n, 1n, BigInt(s.ptr), BigInt(s.len), 0n, 0n, 0n, 0n, 0n));
  check(got === 106, `aff enum nested desc nested ${got}`);
  console.log(`wasm_aff_enum_nested_desc_nested=${got}`);
}
{
  const s = allocString("tu");
  const got = Number(
    e.wasm_aff_enum_nested_desc(4n, 7n, 1n, 2n, BigInt(s.ptr), BigInt(s.len), 0n, 0n, 0n, 0n),
  );
  check(got === 21, `aff enum nested desc tup ${got}`);
  console.log(`wasm_aff_enum_nested_desc_tup=${got}`);
}
{
  const s = allocString("ve");
  const got = Number(
    e.wasm_aff_enum_nested_desc(5n, 1n, 0n, BigInt(s.ptr), BigInt(s.len), 0n, 0n, 0n, 0n, 0n),
  );
  check(got === 3, `aff enum nested desc vec ${got}`);
  console.log(`wasm_aff_enum_nested_desc_vec=${got}`);
}
{
  const s = allocString("bg");
  const got = Number(
    e.wasm_aff_enum_nested_desc(6n, 7n, 1n, 1n, 2n, 3n, 0n, BigInt(s.ptr), BigInt(s.len), 1n),
  );
  check(got === 11015, `aff enum nested desc big ${got}`);
  console.log(`wasm_aff_enum_nested_desc_big=${got}`);
}
e.wasm_aff_enum_nested_opt_make_some(aaOut);
const aaOptSome = showAffOptAt(aaOut);
check(
  aaOptSome === "some:big:7,1,1,2,3,0,op,1",
  `aff enum nested opt make some ${aaOptSome}`,
);
console.log(`wasm_aff_enum_nested_opt_make_some=${aaOptSome}`);
e.wasm_aff_enum_nested_opt_make_none(aaOut);
const aaOptNone = showAffOptAt(aaOut);
check(
  aaOptNone === "none:0,0,0,0,0,0,0,0,0,0",
  `aff enum nested opt make none ${aaOptNone}`,
);
console.log(`wasm_aff_enum_nested_opt_make_none=${aaOptNone}`);
const aaOptText = allocString("oe");
e.wasm_aff_enum_nested_opt_echo(
  aaOut,
  0n,
  2n,
  6n,
  1n,
  BigInt(aaOptText.ptr),
  BigInt(aaOptText.len),
  0n,
  0n,
  0n,
  0n,
  0n,
);
const aaOptEcho = showAffOptAt(aaOut);
check(aaOptEcho === "some:flat:6,1,oe", `aff enum nested opt echo ${aaOptEcho}`);
console.log(`wasm_aff_enum_nested_opt_echo=${aaOptEcho}`);
e.wasm_aff_enum_nested_opt_echo(
  aaOut,
  1n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
);
const aaOptEchoNone = showAffOptAt(aaOut);
check(
  aaOptEchoNone === "none:0,0,0,0,0,0,0,0,0,0",
  `aff enum nested opt echo none ${aaOptEchoNone}`,
);
console.log(`wasm_aff_enum_nested_opt_echo_none=${aaOptEchoNone}`);
e.wasm_aff_enum_nested_res_make_ok(aaOut);
const aaResOk = showAffResAt(aaOut);
check(aaResOk === "ok:flat:9,0,ok", `aff enum nested res make ok ${aaResOk}`);
console.log(`wasm_aff_enum_nested_res_make_ok=${aaResOk}`);
const aaResText = allocString("re");
e.wasm_aff_enum_nested_res_echo(
  aaOut,
  1n,
  5n,
  1n,
  0n,
  BigInt(aaResText.ptr),
  BigInt(aaResText.len),
  0n,
  0n,
  0n,
  0n,
  0n,
);
const aaResEcho = showAffResAt(aaOut);
check(aaResEcho === "err:vec:1,0,re", `aff enum nested res echo ${aaResEcho}`);
console.log(`wasm_aff_enum_nested_res_echo=${aaResEcho}`);
const aaRowsOut = e.octo_alloc(16n);
e.wasm_aff_enum_nested_rows_make(aaRowsOut);
const aaRowsMakeList = readCList(aaRowsOut);
const aaRowsMake = showAffRows(aaRowsMakeList);
check(
  aaRowsMake === "2:flat:1,1,aa;big:2,0,3,4,5,0,bb,1",
  `aff enum nested rows make ${aaRowsMake}`,
);
console.log(`wasm_aff_enum_nested_rows_make=${aaRowsMake}`);
if (aaRowsMakeList.ptr) e.octo_free(aaRowsMakeList.ptr);
const aaRowsInText1 = allocString("cc");
const aaRowsInText2 = allocString("dd");
const aaRowsIn = allocQwordRows(
  [
    [2, 1, 1, aaRowsInText1.ptr, aaRowsInText1.len, 0, 0, 0, 0, 0],
    [6, 2, 1, 4, 5, 6, 0, aaRowsInText2.ptr, aaRowsInText2.len, 0],
  ],
  10,
);
e.wasm_aff_enum_nested_rows_echo(aaRowsOut, aaRowsIn.ptr, BigInt(aaRowsIn.len));
const aaRowsEchoList = readCList(aaRowsOut);
const aaRowsEcho = showAffRows(aaRowsEchoList);
check(
  aaRowsEcho === "2:flat:1,1,cc;big:2,1,4,5,6,0,dd,0",
  `aff enum nested rows echo ${aaRowsEcho}`,
);
console.log(`wasm_aff_enum_nested_rows_echo=${aaRowsEcho}`);
if (aaRowsEchoList.ptr) e.octo_free(aaRowsEchoList.ptr);
const aaOptRowsText = allocString("ee");
const aaOptRowsIn = allocQwordRows(
  [
    [0, 2, 1, 1, aaOptRowsText.ptr, aaOptRowsText.len, 0, 0, 0, 0, 0],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  ],
  11,
);
e.wasm_aff_enum_nested_opt_rows_echo(aaRowsOut, aaOptRowsIn.ptr, BigInt(aaOptRowsIn.len));
const aaOptRowsList = readCList(aaRowsOut);
const aaOptRowsEcho = showAffOptRows(aaOptRowsList);
check(
  aaOptRowsEcho === "2:some:flat:1,1,ee;none:0,0,0,0,0,0,0,0,0,0",
  `aff enum nested opt rows echo ${aaOptRowsEcho}`,
);
console.log(`wasm_aff_enum_nested_opt_rows_echo=${aaOptRowsEcho}`);
if (aaOptRowsList.ptr) e.octo_free(aaOptRowsList.ptr);
e.octo_free(aaRowsOut);
e.octo_free(aaOut);

// D438: affine user structs with nested scalar struct/tuple/vector fields.
function readWsBigAt(base) {
  const w = readCWordsRow(base, 11);
  const text =
    w[9] ? decoder.decode(new Uint8Array(e.memory.buffer, w[8], w[9])) : "";
  return { w, text };
}
function showWsBigAt(base) {
  const { w, text } = readWsBigAt(base);
  return `big:${w[0]},${w[1]},${w[2]},${w[3]},${w[4]},${w[5]},${w[6]},${w[7]},${text},${w[10]}`;
}
function freeWsBigAt(base) {
  const w = readCWordsRow(base, 11);
  if (w[8]) e.octo_free(w[8]);
}
function showWsNestAt(base) {
  const w = readCWordsRow(base, 4);
  const text =
    w[3] ? decoder.decode(new Uint8Array(e.memory.buffer, w[2], w[3])) : "";
  if (w[2]) e.octo_free(w[2]);
  return `nest:${w[0]},${w[1]},${text}`;
}
function showWsOptAt(base) {
  const w = readCWordsRow(base, 12);
  if (w[0] === 0) {
    const text = `some:${showWsBigAt(base + 8)}`;
    freeWsBigAt(base + 8);
    return text;
  }
  return `none:${w.slice(1).join(",")}`;
}
function showWsResAt(base) {
  const w = readCWordsRow(base, 12);
  if (w[0] === 0) {
    const text = `ok:${showWsBigAt(base + 8)}`;
    freeWsBigAt(base + 8);
    return text;
  }
  return `err:${showWsNestAt(base + 8)}`;
}
function showWsRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(showWsBigAt(list.ptr + index * 88));
    freeWsBigAt(list.ptr + index * 88);
  }
  return `${list.len}:${rows.join(";")}`;
}
function showWsOptRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(showWsOptAt(list.ptr + index * 96));
  }
  return `${list.len}:${rows.join(";")}`;
}
const wsOut = e.octo_alloc(160n);
e.wasm_aff_struct_nested_make_big(wsOut);
const wsBig = showWsBigAt(wsOut);
check(wsBig === "big:1,2,1,3,0,4,1,0,bg,1", `aff struct nested make big ${wsBig}`);
console.log(`wasm_aff_struct_nested_make_big=${wsBig}`);
freeWsBigAt(wsOut);
e.wasm_aff_struct_nested_make_nest(wsOut);
const wsNest = showWsNestAt(wsOut);
check(wsNest === "nest:4,1,ne", `aff struct nested make nest ${wsNest}`);
console.log(`wasm_aff_struct_nested_make_nest=${wsNest}`);
const wsEchoText = allocString("ec");
e.wasm_aff_struct_nested_echo(
  wsOut,
  1n,
  2n,
  5n,
  3n,
  2n,
  4n,
  -1n,
  0n,
  BigInt(wsEchoText.ptr),
  BigInt(wsEchoText.len),
  7n,
);
const wsEcho = showWsBigAt(wsOut);
check(
  wsEcho === "big:1,2,1,3,1,4,1,0,ec,1",
  `aff struct nested echo ${wsEcho}`,
);
console.log(`wasm_aff_struct_nested_echo=${wsEcho}`);
freeWsBigAt(wsOut);
{
  const s = allocString("bg");
  const got = Number(
    e.wasm_aff_struct_nested_desc(
      1n,
      2n,
      1n,
      3n,
      0n,
      4n,
      1n,
      0n,
      BigInt(s.ptr),
      BigInt(s.len),
      1n,
    ),
  );
  check(got === 11022, `aff struct nested desc base ${got}`);
  console.log(`wasm_aff_struct_nested_desc_base=${got}`);
}
{
  const s = allocString("zz");
  const got = Number(
    e.wasm_aff_struct_nested_desc(
      7n,
      8n,
      0n,
      9n,
      0n,
      11n,
      0n,
      0n,
      BigInt(s.ptr),
      BigInt(s.len),
      0n,
    ),
  );
  check(got === 37, `aff struct nested desc zero ${got}`);
  console.log(`wasm_aff_struct_nested_desc_zero=${got}`);
}
{
  const s = allocString("bg");
  const got = Number(
    e.wasm_aff_struct_nested_desc(
      1n,
      2n,
      5n,
      3n,
      2n,
      4n,
      -1n,
      0n,
      BigInt(s.ptr),
      BigInt(s.len),
      7n,
    ),
  );
  check(got === 11122, `aff struct nested desc flags ${got}`);
  console.log(`wasm_aff_struct_nested_desc_flags=${got}`);
}
e.wasm_aff_struct_nested_opt_make_some(wsOut);
const wsOptSome = showWsOptAt(wsOut);
check(
  wsOptSome === "some:big:5,6,0,7,1,8,0,1,op,0",
  `aff struct nested opt make some ${wsOptSome}`,
);
console.log(`wasm_aff_struct_nested_opt_make_some=${wsOptSome}`);
e.wasm_aff_struct_nested_opt_make_none(wsOut);
const wsOptNone = showWsOptAt(wsOut);
check(
  wsOptNone === "none:0,0,0,0,0,0,0,0,0,0,0",
  `aff struct nested opt make none ${wsOptNone}`,
);
console.log(`wasm_aff_struct_nested_opt_make_none=${wsOptNone}`);
const wsOptText = allocString("oe");
e.wasm_aff_struct_nested_opt_echo(
  wsOut,
  0n,
  1n,
  2n,
  1n,
  3n,
  0n,
  4n,
  1n,
  0n,
  BigInt(wsOptText.ptr),
  BigInt(wsOptText.len),
  1n,
);
const wsOptEcho = showWsOptAt(wsOut);
check(
  wsOptEcho === "some:big:1,2,1,3,0,4,1,0,oe,1",
  `aff struct nested opt echo ${wsOptEcho}`,
);
console.log(`wasm_aff_struct_nested_opt_echo=${wsOptEcho}`);
e.wasm_aff_struct_nested_opt_echo(
  wsOut,
  1n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
);
const wsOptEchoNone = showWsOptAt(wsOut);
check(
  wsOptEchoNone === "none:0,0,0,0,0,0,0,0,0,0,0",
  `aff struct nested opt echo none ${wsOptEchoNone}`,
);
console.log(`wasm_aff_struct_nested_opt_echo_none=${wsOptEchoNone}`);
e.wasm_aff_struct_nested_res_make_ok(wsOut);
const wsResOk = showWsResAt(wsOut);
check(
  wsResOk === "ok:big:9,1,1,2,0,3,1,1,ok,0",
  `aff struct nested res make ok ${wsResOk}`,
);
console.log(`wasm_aff_struct_nested_res_make_ok=${wsResOk}`);
const wsResText = allocString("re");
e.wasm_aff_struct_nested_res_echo(
  wsOut,
  1n,
  4n,
  0n,
  BigInt(wsResText.ptr),
  BigInt(wsResText.len),
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
);
const wsResEcho = showWsResAt(wsOut);
check(wsResEcho === "err:nest:4,0,re", `aff struct nested res echo ${wsResEcho}`);
console.log(`wasm_aff_struct_nested_res_echo=${wsResEcho}`);
const wsRowsOut = e.octo_alloc(16n);
e.wasm_aff_struct_nested_rows_make(wsRowsOut);
const wsRowsMakeList = readCList(wsRowsOut);
const wsRowsMake = showWsRows(wsRowsMakeList);
check(
  wsRowsMake ===
    "2:big:1,2,1,3,0,4,1,0,aa,1;big:5,6,0,7,1,8,0,1,bb,0",
  `aff struct nested rows make ${wsRowsMake}`,
);
console.log(`wasm_aff_struct_nested_rows_make=${wsRowsMake}`);
if (wsRowsMakeList.ptr) e.octo_free(wsRowsMakeList.ptr);
const wsRowsInText1 = allocString("cc");
const wsRowsInText2 = allocString("dd");
const wsRowsIn = allocQwordRows(
  [
    [1, 2, 1, 3, 0, 4, 1, 0, wsRowsInText1.ptr, wsRowsInText1.len, 1],
    [5, 6, 0, 7, 1, 8, 0, 1, wsRowsInText2.ptr, wsRowsInText2.len, 0],
  ],
  11,
);
e.wasm_aff_struct_nested_rows_echo(wsRowsOut, wsRowsIn.ptr, BigInt(wsRowsIn.len));
const wsRowsEchoList = readCList(wsRowsOut);
const wsRowsEcho = showWsRows(wsRowsEchoList);
check(
  wsRowsEcho ===
    "2:big:1,2,1,3,0,4,1,0,cc,1;big:5,6,0,7,1,8,0,1,dd,0",
  `aff struct nested rows echo ${wsRowsEcho}`,
);
console.log(`wasm_aff_struct_nested_rows_echo=${wsRowsEcho}`);
if (wsRowsEchoList.ptr) e.octo_free(wsRowsEchoList.ptr);
const wsOptRowsText = allocString("ee");
const wsOptRowsIn = allocQwordRows(
  [
    [0, 1, 2, 1, 3, 0, 4, 1, 0, wsOptRowsText.ptr, wsOptRowsText.len, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  ],
  12,
);
e.wasm_aff_struct_nested_opt_rows_echo(wsRowsOut, wsOptRowsIn.ptr, BigInt(wsOptRowsIn.len));
const wsOptRowsList = readCList(wsRowsOut);
const wsOptRowsEcho = showWsOptRows(wsOptRowsList);
check(
  wsOptRowsEcho ===
    "2:some:big:1,2,1,3,0,4,1,0,ee,1;none:0,0,0,0,0,0,0,0,0,0,0",
  `aff struct nested opt rows echo ${wsOptRowsEcho}`,
);
console.log(`wasm_aff_struct_nested_opt_rows_echo=${wsOptRowsEcho}`);
if (wsOptRowsList.ptr) e.octo_free(wsOptRowsList.ptr);
e.octo_free(wsRowsOut);
e.octo_free(wsOut);

// D439: affine structural tuples with nested scalar struct/tuple/vector fields.
function readWtBigAt(base) {
  const w = readCWordsRow(base, 10);
  const text =
    w[8] ? decoder.decode(new Uint8Array(e.memory.buffer, w[7], w[8])) : "";
  return { w, text };
}
function showWtBigAt(base) {
  const { w, text } = readWtBigAt(base);
  return `big:${w[0]},${w[1]},${w[2]},${w[3]},${w[4]},${w[5]},${w[6]},${text},${w[9]}`;
}
function freeWtBigAt(base) {
  const w = readCWordsRow(base, 10);
  if (w[7]) e.octo_free(w[7]);
}
function showWtNestAt(base) {
  const w = readCWordsRow(base, 4);
  const text =
    w[3] ? decoder.decode(new Uint8Array(e.memory.buffer, w[2], w[3])) : "";
  if (w[2]) e.octo_free(w[2]);
  return `nest:${w[0]},${w[1]},${text}`;
}
function showWtStupAt(base) {
  const w = readCWordsRow(base, 4);
  const text =
    w[3] ? decoder.decode(new Uint8Array(e.memory.buffer, w[2], w[3])) : "";
  if (w[2]) e.octo_free(w[2]);
  return `stup:${w[0]},${w[1]},${text}`;
}
function showWtVecAt(base) {
  const w = readCWordsRow(base, 4);
  const text =
    w[3] ? decoder.decode(new Uint8Array(e.memory.buffer, w[2], w[3])) : "";
  if (w[2]) e.octo_free(w[2]);
  return `vec:${w[0]},${w[1]},${text}`;
}
function showWtNestedAt(base) {
  const w = readCWordsRow(base, 5);
  const text =
    w[4] ? decoder.decode(new Uint8Array(e.memory.buffer, w[3], w[4])) : "";
  if (w[3]) e.octo_free(w[3]);
  return `nested:${w[0]},${w[1]},${w[2]},${text}`;
}
function showWtOptAt(base) {
  const w = readCWordsRow(base, 11);
  if (w[0] === 0) {
    const text = `some:${showWtBigAt(base + 8)}`;
    freeWtBigAt(base + 8);
    return text;
  }
  return `none:${w.slice(1).join(",")}`;
}
function showWtResAt(base) {
  const w = readCWordsRow(base, 11);
  if (w[0] === 0) {
    const text = `ok:${showWtBigAt(base + 8)}`;
    freeWtBigAt(base + 8);
    return text;
  }
  return `err:${showWtNestAt(base + 8)}`;
}
function showWtRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(showWtBigAt(list.ptr + index * 80));
    freeWtBigAt(list.ptr + index * 80);
  }
  return `${list.len}:${rows.join(";")}`;
}
function showWtOptRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(showWtOptAt(list.ptr + index * 88));
  }
  return `${list.len}:${rows.join(";")}`;
}
const wtOut = e.octo_alloc(160n);
e.wasm_aff_tuple_nested_nest_make(wtOut);
const wtNest = showWtNestAt(wtOut);
check(wtNest === "nest:4,1,ne", `aff tuple nested make nest ${wtNest}`);
console.log(`wasm_aff_tuple_nested_nest_make=${wtNest}`);
const wtNestText = allocString("ec");
e.wasm_aff_tuple_nested_nest_echo(
  wtOut,
  7n,
  1n,
  BigInt(wtNestText.ptr),
  BigInt(wtNestText.len),
);
const wtNestEcho = showWtNestAt(wtOut);
check(wtNestEcho === "nest:7,1,ec", `aff tuple nested echo nest ${wtNestEcho}`);
console.log(`wasm_aff_tuple_nested_nest_echo=${wtNestEcho}`);
e.wasm_aff_tuple_nested_stup_make(wtOut);
const wtStup = showWtStupAt(wtOut);
check(wtStup === "stup:7,1,st", `aff tuple nested make stup ${wtStup}`);
console.log(`wasm_aff_tuple_nested_stup_make=${wtStup}`);
const wtStupText = allocString("st");
e.wasm_aff_tuple_nested_stup_echo(
  wtOut,
  2n,
  0n,
  BigInt(wtStupText.ptr),
  BigInt(wtStupText.len),
);
const wtStupEcho = showWtStupAt(wtOut);
check(wtStupEcho === "stup:2,0,st", `aff tuple nested echo stup ${wtStupEcho}`);
console.log(`wasm_aff_tuple_nested_stup_echo=${wtStupEcho}`);
e.wasm_aff_tuple_nested_vec_make(wtOut);
const wtVec = showWtVecAt(wtOut);
check(wtVec === "vec:1,0,ve", `aff tuple nested make vec ${wtVec}`);
console.log(`wasm_aff_tuple_nested_vec_make=${wtVec}`);
const wtVecText = allocString("ve");
e.wasm_aff_tuple_nested_vec_echo(
  wtOut,
  0n,
  1n,
  BigInt(wtVecText.ptr),
  BigInt(wtVecText.len),
);
const wtVecEcho = showWtVecAt(wtOut);
check(wtVecEcho === "vec:0,1,ve", `aff tuple nested echo vec ${wtVecEcho}`);
console.log(`wasm_aff_tuple_nested_vec_echo=${wtVecEcho}`);
e.wasm_aff_tuple_nested_nested_make(wtOut);
const wtNested = showWtNestedAt(wtOut);
check(wtNested === "nested:5,6,0,ns", `aff tuple nested make nested ${wtNested}`);
console.log(`wasm_aff_tuple_nested_nested_make=${wtNested}`);
const wtNestedText = allocString("ns");
e.wasm_aff_tuple_nested_nested_echo(
  wtOut,
  7n,
  8n,
  1n,
  BigInt(wtNestedText.ptr),
  BigInt(wtNestedText.len),
);
const wtNestedEcho = showWtNestedAt(wtOut);
check(
  wtNestedEcho === "nested:7,8,1,ns",
  `aff tuple nested echo nested ${wtNestedEcho}`,
);
console.log(`wasm_aff_tuple_nested_nested_echo=${wtNestedEcho}`);
e.wasm_aff_tuple_nested_big_make(wtOut);
const wtBig = showWtBigAt(wtOut);
check(wtBig === "big:1,2,1,3,0,1,0,bg,1", `aff tuple nested make big ${wtBig}`);
console.log(`wasm_aff_tuple_nested_big_make=${wtBig}`);
freeWtBigAt(wtOut);
const wtEchoText = allocString("ec");
e.wasm_aff_tuple_nested_big_echo(
  wtOut,
  1n,
  2n,
  0n,
  3n,
  1n,
  0n,
  1n,
  BigInt(wtEchoText.ptr),
  BigInt(wtEchoText.len),
  0n,
);
const wtEcho = showWtBigAt(wtOut);
check(
  wtEcho === "big:1,2,0,3,1,0,1,ec,0",
  `aff tuple nested echo big ${wtEcho}`,
);
console.log(`wasm_aff_tuple_nested_big_echo=${wtEcho}`);
freeWtBigAt(wtOut);
{
  const s = allocString("dg");
  const got = Number(
    e.wasm_aff_tuple_nested_desc(
      1n,
      2n,
      1n,
      3n,
      0n,
      1n,
      0n,
      BigInt(s.ptr),
      BigInt(s.len),
      1n,
    ),
  );
  check(got === 11018, `aff tuple nested desc base ${got}`);
  console.log(`wasm_aff_tuple_nested_desc_base=${got}`);
}
{
  const s = allocString("zz");
  const got = Number(
    e.wasm_aff_tuple_nested_desc(
      1n,
      2n,
      0n,
      3n,
      0n,
      0n,
      0n,
      BigInt(s.ptr),
      BigInt(s.len),
      0n,
    ),
  );
  check(got === 8, `aff tuple nested desc zero ${got}`);
  console.log(`wasm_aff_tuple_nested_desc_zero=${got}`);
}
e.wasm_aff_tuple_nested_opt_make_some(wtOut);
const wtOptSome = showWtOptAt(wtOut);
check(
  wtOptSome === "some:big:1,2,1,3,0,1,0,op,1",
  `aff tuple nested opt make some ${wtOptSome}`,
);
console.log(`wasm_aff_tuple_nested_opt_make_some=${wtOptSome}`);
e.wasm_aff_tuple_nested_opt_make_none(wtOut);
const wtOptNone = showWtOptAt(wtOut);
check(
  wtOptNone === "none:0,0,0,0,0,0,0,0,0,0",
  `aff tuple nested opt make none ${wtOptNone}`,
);
console.log(`wasm_aff_tuple_nested_opt_make_none=${wtOptNone}`);
const wtOptText = allocString("oe");
e.wasm_aff_tuple_nested_opt_echo(
  wtOut,
  0n,
  1n,
  2n,
  0n,
  3n,
  1n,
  0n,
  1n,
  BigInt(wtOptText.ptr),
  BigInt(wtOptText.len),
  0n,
);
const wtOptEcho = showWtOptAt(wtOut);
check(
  wtOptEcho === "some:big:1,2,0,3,1,0,1,oe,0",
  `aff tuple nested opt echo ${wtOptEcho}`,
);
console.log(`wasm_aff_tuple_nested_opt_echo=${wtOptEcho}`);
e.wasm_aff_tuple_nested_opt_echo(
  wtOut,
  1n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
  0n,
);
const wtOptEchoNone = showWtOptAt(wtOut);
check(
  wtOptEchoNone === "none:0,0,0,0,0,0,0,0,0,0",
  `aff tuple nested opt echo none ${wtOptEchoNone}`,
);
console.log(`wasm_aff_tuple_nested_opt_echo_none=${wtOptEchoNone}`);
e.wasm_aff_tuple_nested_res_make_ok(wtOut);
const wtResOk = showWtResAt(wtOut);
check(
  wtResOk === "ok:big:1,2,1,3,0,1,0,ok,1",
  `aff tuple nested res make ok ${wtResOk}`,
);
console.log(`wasm_aff_tuple_nested_res_make_ok=${wtResOk}`);
e.wasm_aff_tuple_nested_res_make_err(wtOut);
const wtResErr = showWtResAt(wtOut);
check(
  wtResErr === "err:nest:4,0,ee",
  `aff tuple nested res make err ${wtResErr}`,
);
console.log(`wasm_aff_tuple_nested_res_make_err=${wtResErr}`);
const wtResText = allocString("re");
e.wasm_aff_tuple_nested_res_echo(
  wtOut,
  0n,
  1n,
  2n,
  1n,
  3n,
  0n,
  1n,
  0n,
  BigInt(wtResText.ptr),
  BigInt(wtResText.len),
  1n,
);
const wtResEcho = showWtResAt(wtOut);
check(
  wtResEcho === "ok:big:1,2,1,3,0,1,0,re,1",
  `aff tuple nested res echo ${wtResEcho}`,
);
console.log(`wasm_aff_tuple_nested_res_echo=${wtResEcho}`);
const wtRowsOut = e.octo_alloc(16n);
e.wasm_aff_tuple_nested_rows_make(wtRowsOut);
const wtRowsMakeList = readCList(wtRowsOut);
const wtRowsMake = showWtRows(wtRowsMakeList);
check(
  wtRowsMake ===
    "2:big:1,2,1,3,0,1,0,aa,1;big:5,6,0,7,1,0,1,bb,0",
  `aff tuple nested rows make ${wtRowsMake}`,
);
console.log(`wasm_aff_tuple_nested_rows_make=${wtRowsMake}`);
if (wtRowsMakeList.ptr) e.octo_free(wtRowsMakeList.ptr);
const wtRowsInText1 = allocString("cc");
const wtRowsInText2 = allocString("dd");
const wtRowsIn = allocQwordRows(
  [
    [1, 2, 1, 3, 0, 1, 0, wtRowsInText1.ptr, wtRowsInText1.len, 1],
    [5, 6, 0, 7, 1, 0, 1, wtRowsInText2.ptr, wtRowsInText2.len, 0],
  ],
  10,
);
e.wasm_aff_tuple_nested_rows_echo(wtRowsOut, wtRowsIn.ptr, BigInt(wtRowsIn.len));
const wtRowsEchoList = readCList(wtRowsOut);
const wtRowsEcho = showWtRows(wtRowsEchoList);
check(
  wtRowsEcho ===
    "2:big:1,2,1,3,0,1,0,cc,1;big:5,6,0,7,1,0,1,dd,0",
  `aff tuple nested rows echo ${wtRowsEcho}`,
);
console.log(`wasm_aff_tuple_nested_rows_echo=${wtRowsEcho}`);
if (wtRowsEchoList.ptr) e.octo_free(wtRowsEchoList.ptr);
const wtOptRowsText = allocString("ee");
const wtOptRowsIn = allocQwordRows(
  [
    [0, 1, 2, 1, 3, 0, 1, 0, wtOptRowsText.ptr, wtOptRowsText.len, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  ],
  11,
);
e.wasm_aff_tuple_nested_opt_rows_echo(wtRowsOut, wtOptRowsIn.ptr, BigInt(wtOptRowsIn.len));
const wtOptRowsList = readCList(wtRowsOut);
const wtOptRowsEcho = showWtOptRows(wtOptRowsList);
check(
  wtOptRowsEcho ===
    "2:some:big:1,2,1,3,0,1,0,ee,1;none:0,0,0,0,0,0,0,0,0,0",
  `aff tuple nested opt rows echo ${wtOptRowsEcho}`,
);
console.log(`wasm_aff_tuple_nested_opt_rows_echo=${wtOptRowsEcho}`);
if (wtOptRowsList.ptr) e.octo_free(wtOptRowsList.ptr);
e.octo_free(wtRowsOut);
e.octo_free(wtOut);

// D440: affine user structs with nested affine tuple fields.
function showWAsRecAt(base) {
  const w = readCWordsRow(base, 7);
  const t =
    w[4] ? decoder.decode(new Uint8Array(e.memory.buffer, w[3], w[4])) : "";
  const s =
    w[6] ? decoder.decode(new Uint8Array(e.memory.buffer, w[5], w[6])) : "";
  if (w[3]) e.octo_free(w[3]);
  if (w[5]) e.octo_free(w[5]);
  return `rec:${w[0]},${w[1]},${w[2]},${t},${s}`;
}
function showWAsDeepAt(base) {
  const w = readCWordsRow(base, 8);
  const t =
    w[5] ? decoder.decode(new Uint8Array(e.memory.buffer, w[4], w[5])) : "";
  const q =
    w[7] ? decoder.decode(new Uint8Array(e.memory.buffer, w[6], w[7])) : "";
  if (w[4]) e.octo_free(w[4]);
  if (w[6]) e.octo_free(w[6]);
  return `deep:${w[0]},${w[1]},${w[2]},${w[3]},${t},${q}`;
}
function showWAsMixAt(base) {
  const w = readCWordsRow(base, 9);
  const t =
    w[6] ? decoder.decode(new Uint8Array(e.memory.buffer, w[5], w[6])) : "";
  const s =
    w[8] ? decoder.decode(new Uint8Array(e.memory.buffer, w[7], w[8])) : "";
  if (w[5]) e.octo_free(w[5]);
  if (w[7]) e.octo_free(w[7]);
  return `mix:${w[0]},${w[1]},${w[2]},${w[3]},${w[4]},${t},${s}`;
}
function showWAsOptRecAt(base) {
  const w = readCWordsRow(base, 8);
  if (w[0] === 0) {
    return `some:${showWAsRecAt(base + 8)}`;
  }
  return `none:${w.slice(1).join(",")}`;
}
function showWAsResAt(base) {
  const w = readCWordsRow(base, 9);
  if (w[0] === 0) {
    return `ok:${showWAsDeepAt(base + 8)}`;
  }
  return `err:${showWAsRecAt(base + 8)}`;
}
function showWAsRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(showWAsRecAt(list.ptr + index * 56));
  }
  return `${list.len}:${rows.join(";")}`;
}
const wuOut = e.octo_alloc(160n);
e.wasm_aff_struct_tuple_rec_make(wuOut);
const wuRecMake = showWAsRecAt(wuOut);
check(wuRecMake === "rec:3,4,1,rt,rs", `aff struct tuple rec make ${wuRecMake}`);
console.log(`wasm_aff_struct_tuple_rec_make=${wuRecMake}`);
const wuRecText1 = allocString("rt");
const wuRecText2 = allocString("rx");
e.wasm_aff_struct_tuple_rec_echo(
  wuOut,
  7n,
  8n,
  0n,
  BigInt(wuRecText1.ptr),
  BigInt(wuRecText1.len),
  BigInt(wuRecText2.ptr),
  BigInt(wuRecText2.len),
);
const wuRecEcho = showWAsRecAt(wuOut);
check(wuRecEcho === "rec:7,8,0,rt,rx", `aff struct tuple rec echo ${wuRecEcho}`);
console.log(`wasm_aff_struct_tuple_rec_echo=${wuRecEcho}`);
e.wasm_aff_struct_tuple_deep_make(wuOut);
const wuDeepMake = showWAsDeepAt(wuOut);
check(wuDeepMake === "deep:1,5,6,0,dn,ds", `aff struct tuple deep make ${wuDeepMake}`);
console.log(`wasm_aff_struct_tuple_deep_make=${wuDeepMake}`);
const wuDeepText1 = allocString("dn");
const wuDeepText2 = allocString("dx");
e.wasm_aff_struct_tuple_deep_echo(
  wuOut,
  0n,
  2n,
  3n,
  1n,
  BigInt(wuDeepText1.ptr),
  BigInt(wuDeepText1.len),
  BigInt(wuDeepText2.ptr),
  BigInt(wuDeepText2.len),
);
const wuDeepEcho = showWAsDeepAt(wuOut);
check(wuDeepEcho === "deep:0,2,3,1,dn,dx", `aff struct tuple deep echo ${wuDeepEcho}`);
console.log(`wasm_aff_struct_tuple_deep_echo=${wuDeepEcho}`);
e.wasm_aff_struct_tuple_mix_make(wuOut);
const wuMixMake = showWAsMixAt(wuOut);
check(wuMixMake === "mix:1,2,1,0,1,mt,ms", `aff struct tuple mix make ${wuMixMake}`);
console.log(`wasm_aff_struct_tuple_mix_make=${wuMixMake}`);
const wuMixText1 = allocString("mt");
const wuMixText2 = allocString("mx");
e.wasm_aff_struct_tuple_mix_echo(
  wuOut,
  4n,
  5n,
  0n,
  1n,
  0n,
  BigInt(wuMixText1.ptr),
  BigInt(wuMixText1.len),
  BigInt(wuMixText2.ptr),
  BigInt(wuMixText2.len),
);
const wuMixEcho = showWAsMixAt(wuOut);
check(wuMixEcho === "mix:4,5,0,1,0,mt,mx", `aff struct tuple mix echo ${wuMixEcho}`);
console.log(`wasm_aff_struct_tuple_mix_echo=${wuMixEcho}`);
const wuOptText1 = allocString("oe");
const wuOptText2 = allocString("os");
e.wasm_aff_struct_tuple_opt_echo(
  wuOut,
  0n,
  1n,
  2n,
  0n,
  BigInt(wuOptText1.ptr),
  BigInt(wuOptText1.len),
  BigInt(wuOptText2.ptr),
  BigInt(wuOptText2.len),
);
const wuOptEcho = showWAsOptRecAt(wuOut);
check(wuOptEcho === "some:rec:1,2,0,oe,os", `aff struct tuple opt echo ${wuOptEcho}`);
console.log(`wasm_aff_struct_tuple_opt_echo=${wuOptEcho}`);
e.wasm_aff_struct_tuple_opt_none(wuOut);
const wuOptNone = showWAsOptRecAt(wuOut);
check(wuOptNone === "none:0,0,0,0,0,0,0", `aff struct tuple opt none ${wuOptNone}`);
console.log(`wasm_aff_struct_tuple_opt_none=${wuOptNone}`);
const wuResText1 = allocString("re");
const wuResText2 = allocString("rq");
e.wasm_aff_struct_tuple_res_echo(
  wuOut,
  0n,
  1n,
  2n,
  3n,
  1n,
  BigInt(wuResText1.ptr),
  BigInt(wuResText1.len),
  BigInt(wuResText2.ptr),
  BigInt(wuResText2.len),
);
const wuResEchoOk = showWAsResAt(wuOut);
check(wuResEchoOk === "ok:deep:1,2,3,1,re,rq", `aff struct tuple res echo ok ${wuResEchoOk}`);
console.log(`wasm_aff_struct_tuple_res_echo_ok=${wuResEchoOk}`);
const wuResText3 = allocString("er");
const wuResText4 = allocString("es");
e.wasm_aff_struct_tuple_res_echo(
  wuOut,
  1n,
  9n,
  10n,
  0n,
  BigInt(wuResText3.ptr),
  BigInt(wuResText3.len),
  BigInt(wuResText4.ptr),
  BigInt(wuResText4.len),
  0n,
);
const wuResEchoErr = showWAsResAt(wuOut);
check(wuResEchoErr === "err:rec:9,10,0,er,es", `aff struct tuple res echo err ${wuResEchoErr}`);
console.log(`wasm_aff_struct_tuple_res_echo_err=${wuResEchoErr}`);
const wuRowsOut = e.octo_alloc(16n);
e.wasm_aff_struct_tuple_rows_make(wuRowsOut);
const wuRowsMakeList = readCList(wuRowsOut);
const wuRowsMake = showWAsRows(wuRowsMakeList);
check(
  wuRowsMake === "2:rec:1,2,1,aa,sa;rec:5,6,0,bb,sb",
  `aff struct tuple rows make ${wuRowsMake}`,
);
console.log(`wasm_aff_struct_tuple_rows_make=${wuRowsMake}`);
if (wuRowsMakeList.ptr) e.octo_free(wuRowsMakeList.ptr);
const wuRowsText1 = allocString("cc");
const wuRowsText2 = allocString("cs");
const wuRowsText3 = allocString("dd");
const wuRowsText4 = allocString("ds");
const wuRowsIn = allocQwordRows(
  [
    [1, 2, 1, wuRowsText1.ptr, wuRowsText1.len, wuRowsText2.ptr, wuRowsText2.len],
    [5, 6, 0, wuRowsText3.ptr, wuRowsText3.len, wuRowsText4.ptr, wuRowsText4.len],
  ],
  7,
);
e.wasm_aff_struct_tuple_rows_echo(wuRowsOut, wuRowsIn.ptr, BigInt(wuRowsIn.len));
const wuRowsEchoList = readCList(wuRowsOut);
const wuRowsEcho = showWAsRows(wuRowsEchoList);
check(
  wuRowsEcho === "2:rec:1,2,1,cc,cs;rec:5,6,0,dd,ds",
  `aff struct tuple rows echo ${wuRowsEcho}`,
);
console.log(`wasm_aff_struct_tuple_rows_echo=${wuRowsEcho}`);
if (wuRowsEchoList.ptr) e.octo_free(wuRowsEchoList.ptr);
e.octo_free(wuRowsOut);
e.octo_free(wuOut);

// D441: affine user enums with nested affine tuple fields.
function showWVeAt(base) {
  const w = readCWordsRow(base, 9);
  const read = (ptr, len) => {
    if (!ptr) return "";
    const text = decoder.decode(new Uint8Array(e.memory.buffer, ptr, len));
    e.octo_free(ptr);
    return text;
  };
  if (w[0] === 0) return "empty";
  if (w[0] === 1) return `text:${read(w[1], w[2])}`;
  if (w[0] === 2) return `pair:${w[1]},${w[2]},${read(w[3], w[4])}`;
  if (w[0] === 3) return `tup:${read(w[1], w[2])},${w[3]},${read(w[4], w[5])}`;
  if (w[0] === 4) {
    return `deep:${w[1]},${w[2]},${w[3]},${read(w[4], w[5])},${read(w[6], w[7])}`;
  }
  if (w[0] === 5) {
    return `mix:${read(w[1], w[2])},${w[3]},${w[4]},${w[5]},${w[6]},${read(w[7], w[8])}`;
  }
  return `bad:${w.join(",")}`;
}
function showWVeOptAt(base) {
  const w = readCWordsRow(base, 10);
  if (w[0] === 0) return `some:${showWVeAt(base + 8)}`;
  return `none:${w.slice(1).join(",")}`;
}
function showWVeResAt(base) {
  const w = readCWordsRow(base, 10);
  if (w[0] === 0) return `ok:${showWVeAt(base + 8)}`;
  return `err:${showWVeAt(base + 8)}`;
}
function showWVeRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(showWVeAt(list.ptr + index * 72));
  }
  return `${list.len}:${rows.join(";")}`;
}
function showWVeOptRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(showWVeOptAt(list.ptr + index * 80));
  }
  return `${list.len}:${rows.join(";")}`;
}
const weOut = e.octo_alloc(160n);
for (const [name, expected] of [
  ["make_empty", "empty"],
  ["make_text", "text:tx"],
  ["make_pair", "pair:3,1,pr"],
  ["make_tup", "tup:tp,4,tu"],
  ["make_deep", "deep:1,5,0,dn,ds"],
  ["make_mix", "mix:mx,6,1,1,0,mt"],
]) {
  e[`wasm_aff_enum_tuple_${name}`](weOut);
  const got = showWVeAt(weOut);
  check(got === expected, `aff enum tuple ${name} ${got}`);
  console.log(`wasm_aff_enum_tuple_${name}=${got}`);
}
{
  const got = Number(e.wasm_aff_enum_tuple_desc(0n, 0n, 0n, 0n, 0n, 0n, 0n, 0n, 0n));
  check(got === 0, `aff enum tuple desc empty ${got}`);
  console.log(`wasm_aff_enum_tuple_desc_empty=${got}`);
}
{
  const s1 = allocString("tp");
  const s2 = allocString("tu");
  const got = Number(
    e.wasm_aff_enum_tuple_desc(
      3n,
      BigInt(s1.ptr),
      BigInt(s1.len),
      4n,
      BigInt(s2.ptr),
      BigInt(s2.len),
      0n,
      0n,
      0n,
    ),
  );
  check(got === 8, `aff enum tuple desc tup ${got}`);
  console.log(`wasm_aff_enum_tuple_desc_tup=${got}`);
}
{
  const s1 = allocString("dn");
  const s2 = allocString("ds");
  const got = Number(
    e.wasm_aff_enum_tuple_desc(
      4n,
      1n,
      5n,
      0n,
      BigInt(s1.ptr),
      BigInt(s1.len),
      BigInt(s2.ptr),
      BigInt(s2.len),
      0n,
    ),
  );
  check(got === 104, `aff enum tuple desc deep ${got}`);
  console.log(`wasm_aff_enum_tuple_desc_deep=${got}`);
}
{
  const s1 = allocString("mt");
  const s2 = allocString("mx");
  const got = Number(
    e.wasm_aff_enum_tuple_desc(
      5n,
      BigInt(s2.ptr),
      BigInt(s2.len),
      6n,
      1n,
      1n,
      0n,
      BigInt(s1.ptr),
      BigInt(s1.len),
    ),
  );
  check(got === 3010, `aff enum tuple desc mix ${got}`);
  console.log(`wasm_aff_enum_tuple_desc_mix=${got}`);
}
{
  const s1 = allocString("et");
  const s2 = allocString("ex");
  e.wasm_aff_enum_tuple_echo(
    weOut,
    3n,
    BigInt(s1.ptr),
    BigInt(s1.len),
    8n,
    BigInt(s2.ptr),
    BigInt(s2.len),
    0n,
    0n,
    0n,
  );
  const got = showWVeAt(weOut);
  check(got === "tup:et,8,ex", `aff enum tuple echo tup ${got}`);
  console.log(`wasm_aff_enum_tuple_echo_tup=${got}`);
}
{
  const s1 = allocString("em");
  const s2 = allocString("ex");
  e.wasm_aff_enum_tuple_echo(
    weOut,
    5n,
    BigInt(s1.ptr),
    BigInt(s1.len),
    2n,
    0n,
    1n,
    1n,
    BigInt(s2.ptr),
    BigInt(s2.len),
  );
  const got = showWVeAt(weOut);
  check(got === "mix:em,2,0,1,1,ex", `aff enum tuple echo mix ${got}`);
  console.log(`wasm_aff_enum_tuple_echo_mix=${got}`);
}
e.wasm_aff_enum_tuple_opt_some(weOut);
const weOptSome = showWVeOptAt(weOut);
check(weOptSome === "some:tup:os,7,ot", `aff enum tuple opt some ${weOptSome}`);
console.log(`wasm_aff_enum_tuple_opt_some=${weOptSome}`);
e.wasm_aff_enum_tuple_opt_none(weOut);
const weOptNone = showWVeOptAt(weOut);
check(
  weOptNone === "none:0,0,0,0,0,0,0,0,0",
  `aff enum tuple opt none ${weOptNone}`,
);
console.log(`wasm_aff_enum_tuple_opt_none=${weOptNone}`);
{
  const s1 = allocString("oe");
  const s2 = allocString("ot");
  e.wasm_aff_enum_tuple_opt_echo(
    weOut,
    0n,
    3n,
    BigInt(s1.ptr),
    BigInt(s1.len),
    7n,
    BigInt(s2.ptr),
    BigInt(s2.len),
    0n,
    0n,
    0n,
  );
  const got = showWVeOptAt(weOut);
  check(got === "some:tup:oe,7,ot", `aff enum tuple opt echo ${got}`);
  console.log(`wasm_aff_enum_tuple_opt_echo=${got}`);
}
e.wasm_aff_enum_tuple_res_ok(weOut);
const weResOk = showWVeResAt(weOut);
check(weResOk === "ok:deep:0,8,1,ok,os", `aff enum tuple res ok ${weResOk}`);
console.log(`wasm_aff_enum_tuple_res_ok=${weResOk}`);
e.wasm_aff_enum_tuple_res_err(weOut);
const weResErr = showWVeResAt(weOut);
check(
  weResErr === "err:mix:er,9,0,0,1,ee",
  `aff enum tuple res err ${weResErr}`,
);
console.log(`wasm_aff_enum_tuple_res_err=${weResErr}`);
{
  const s1 = allocString("re");
  const s2 = allocString("rd");
  e.wasm_aff_enum_tuple_res_echo(
    weOut,
    0n,
    4n,
    0n,
    2n,
    1n,
    BigInt(s1.ptr),
    BigInt(s1.len),
    BigInt(s2.ptr),
    BigInt(s2.len),
    0n,
  );
  const got = showWVeResAt(weOut);
  check(got === "ok:deep:0,2,1,re,rd", `aff enum tuple res echo ok ${got}`);
  console.log(`wasm_aff_enum_tuple_res_echo_ok=${got}`);
}
{
  const s1 = allocString("ex");
  const s2 = allocString("ee");
  e.wasm_aff_enum_tuple_res_echo(
    weOut,
    1n,
    5n,
    BigInt(s1.ptr),
    BigInt(s1.len),
    2n,
    1n,
    1n,
    0n,
    BigInt(s2.ptr),
    BigInt(s2.len),
  );
  const got = showWVeResAt(weOut);
  check(got === "err:mix:ex,2,1,1,0,ee", `aff enum tuple res echo err ${got}`);
  console.log(`wasm_aff_enum_tuple_res_echo_err=${got}`);
}
e.wasm_aff_enum_tuple_rows_make(weOut);
const weRowsMakeList = readCList(weOut);
const weRowsMake = showWVeRows(weRowsMakeList);
check(
  weRowsMake === "2:pair:1,1,aa;tup:bb,2,bc",
  `aff enum tuple rows make ${weRowsMake}`,
);
console.log(`wasm_aff_enum_tuple_rows_make=${weRowsMake}`);
if (weRowsMakeList.ptr) e.octo_free(weRowsMakeList.ptr);
{
  const s1 = allocString("aa");
  const s2 = allocString("bb");
  const s3 = allocString("cc");
  const weRowsIn = allocQwordRows(
    [
      [2, 1, 1, s1.ptr, s1.len, 0, 0, 0, 0],
      [3, s2.ptr, s2.len, 2, s3.ptr, s3.len, 0, 0, 0],
    ],
    9,
  );
  e.wasm_aff_enum_tuple_rows_echo(weOut, weRowsIn.ptr, BigInt(weRowsIn.len));
  const list = readCList(weOut);
  const got = showWVeRows(list);
  check(got === "2:pair:1,1,aa;tup:bb,2,cc", `aff enum tuple rows echo ${got}`);
  console.log(`wasm_aff_enum_tuple_rows_echo=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
{
  const s1 = allocString("op");
  const weOptRowsIn = allocQwordRows(
    [
      [0, 2, 1, 0, s1.ptr, s1.len, 0, 0, 0, 0],
      [1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    ],
    10,
  );
  e.wasm_aff_enum_tuple_opt_rows_echo(weOut, weOptRowsIn.ptr, BigInt(weOptRowsIn.len));
  const list = readCList(weOut);
  const got = showWVeOptRows(list);
  check(
    got === "2:some:pair:1,0,op;none:0,0,0,0,0,0,0,0,0",
    `aff enum tuple opt rows echo ${got}`,
  );
  console.log(`wasm_aff_enum_tuple_opt_rows_echo=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
e.octo_free(weOut);


// D442: affine user structs and affine-payload user enums with nested
// affine user struct / affine-payload user enum fields.
function wvnRead(ptr, len) {
  if (!ptr) return "";
  const text = decoder.decode(new Uint8Array(e.memory.buffer, ptr, len));
  e.octo_free(ptr);
  return text;
}
function showWVnToneAt(base) {
  const w = readCWordsRow(base, 4);
  if (w[0] === 0) return "tone:silent";
  if (w[0] === 1) return `tone:sound(${wvnRead(w[1], w[2])})`;
  if (w[0] === 2) return `tone:duo(${w[1]},${wvnRead(w[2], w[3])})`;
  return `tone:bad(${w.join(",")})`;
}
function showWVnLeafAt(base) {
  const w = readCWordsRow(base, 5);
  return `leaf(${w[0]},${wvnRead(w[1], w[2])},${w[3]},${w[4]})`;
}
function showWVnBoxAt(base) {
  const w = readCWordsRow(base, 15);
  const tone = showWVnToneAt(base);
  const leaf = showWVnLeafAt(base + 32);
  const flag = w[9];
  const label = wvnRead(w[10], w[11]);
  const pairInt = w[12];
  const pairStr = wvnRead(w[13], w[14]);
  return `box(${tone};${leaf};${flag};${label};${pairInt},${pairStr})`;
}
function showWVnTreeAt(base) {
  const w = readCWordsRow(base, 16);
  if (w[0] === 0) return "nil";
  if (w[0] === 1) return `one(${showWVnBoxAt(base + 8)})`;
  if (w[0] === 2) {
    return `two(${showWVnToneAt(base + 8)};${showWVnLeafAt(base + 40)})`;
  }
  if (w[0] === 3) {
    return `three(${wvnRead(w[1], w[2])},${w[3]},${wvnRead(w[4], w[5])})`;
  }
  return `tree:bad(${w.join(",")})`;
}
function showWVnOptBoxAt(base) {
  const w = readCWordsRow(base, 16);
  if (w[0] === 0) return `some[${showWVnBoxAt(base + 8)}]`;
  return "none";
}
function showWVnResTreeAt(base) {
  const w = readCWordsRow(base, 17);
  if (w[0] === 0) return `ok[${showWVnTreeAt(base + 8)}]`;
  return `err[${showWVnTreeAt(base + 8)}]`;
}
function showWVnBoxRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(showWVnBoxAt(list.ptr + index * 120));
  }
  return `${list.len}:${rows.join(";")}`;
}
function showWVnOptTreeAt(base) {
  const w = readCWordsRow(base, 17);
  if (w[0] === 0) return `some[${showWVnTreeAt(base + 8)}]`;
  return "none";
}
function showWVnOptTreeRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(showWVnOptTreeAt(list.ptr + index * 136));
  }
  return `${list.len}:${rows.join(";")}`;
}
const wnOut = e.octo_alloc(320n);
{
  const s = allocString("el");
  e.wasm_aff_nested_leaf_echo(wnOut, 12n, BigInt(s.ptr), BigInt(s.len), 34n, 1n);
  const got = showWVnLeafAt(wnOut);
  check(got === "leaf(12,el,34,1)", `aff nested leaf echo ${got}`);
  console.log(`wasm_aff_nested_leaf_echo=${got}`);
}
{
  const s = allocString("td");
  e.wasm_aff_nested_tone_echo(wnOut, 2n, 6n, BigInt(s.ptr), BigInt(s.len));
  const got = showWVnToneAt(wnOut);
  check(got === "tone:duo(6,td)", `aff nested tone echo ${got}`);
  console.log(`wasm_aff_nested_tone_echo=${got}`);
}
e.wasm_aff_nested_box_make(wnOut);
{
  const got = showWVnBoxAt(wnOut);
  check(got === "box(tone:sound(sn);leaf(7,lf,3,1);1;bx;9,pr)", `aff nested box make ${got}`);
  console.log(`wasm_aff_nested_box_make=${got}`);
}
for (const [name, expected] of [
  ["make_nil", "nil"],
  ["make_one", "one(box(tone:sound(sn);leaf(7,lf,3,1);1;bx;9,pr))"],
  ["make_two", "two(tone:duo(5,du);leaf(8,t2,4,0))"],
  ["make_three", "three(th,0,tr)"],
]) {
  e[`wasm_aff_nested_tree_${name}`](wnOut);
  const got = showWVnTreeAt(wnOut);
  check(got === expected, `aff nested tree ${name} ${got}`);
  console.log(`wasm_aff_nested_tree_${name}=${got}`);
}
{
  const s1 = allocString("bx2");
  const s2 = allocString("bd2");
  const s3 = allocString("bl2");
  const s4 = allocString("bp2");
  e.wasm_aff_nested_box_echo(
    wnOut,
    2n,
    6n,
    BigInt(s2.ptr),
    BigInt(s2.len),
    22n,
    BigInt(s3.ptr),
    BigInt(s3.len),
    44n,
    0n,
    0n,
    BigInt(s1.ptr),
    BigInt(s1.len),
    55n,
    BigInt(s4.ptr),
    BigInt(s4.len),
  );
  const got = showWVnBoxAt(wnOut);
  check(
    got === "box(tone:duo(6,bd2);leaf(22,bl2,44,0);0;bx2;55,bp2)",
    `aff nested box echo ${got}`,
  );
  console.log(`wasm_aff_nested_box_echo=${got}`);
}
{
  const s1 = allocString("t3");
  const s2 = allocString("t4");
  e.wasm_aff_nested_tree_echo(
    wnOut,
    3n,
    BigInt(s1.ptr),
    BigInt(s1.len),
    1n,
    BigInt(s2.ptr),
    BigInt(s2.len),
    0n,
    0n,
    0n,
    0n,
    0n,
    0n,
    0n,
    0n,
    0n,
    0n,
  );
  const got = showWVnTreeAt(wnOut);
  check(got === "three(t3,1,t4)", `aff nested tree echo ${got}`);
  console.log(`wasm_aff_nested_tree_echo=${got}`);
}
{
  const s1 = allocString("d3");
  const s2 = allocString("d4");
  const got = Number(
    e.wasm_aff_nested_tree_desc(
      3n,
      BigInt(s1.ptr),
      BigInt(s1.len),
      1n,
      BigInt(s2.ptr),
      BigInt(s2.len),
      0n,
      0n,
      0n,
      0n,
      0n,
      0n,
      0n,
      0n,
      0n,
      0n,
    ),
  );
  check(got === 1004, `aff nested tree desc three ${got}`);
  console.log(`wasm_aff_nested_tree_desc_three=${got}`);
}
{
  const s1 = allocString("sd");
  const s2 = allocString("df");
  const s3 = allocString("bl");
  const s4 = allocString("pl");
  const got = Number(
    e.wasm_aff_nested_tree_desc(
      1n,
      1n,
      BigInt(s1.ptr),
      BigInt(s1.len),
      0n,
      17n,
      BigInt(s2.ptr),
      BigInt(s2.len),
      23n,
      1n,
      1n,
      BigInt(s3.ptr),
      BigInt(s3.len),
      31n,
      BigInt(s4.ptr),
      BigInt(s4.len),
    ),
  );
  check(got === 78, `aff nested tree desc one ${got}`);
  console.log(`wasm_aff_nested_tree_desc_one=${got}`);
}
{
  const s1 = allocString("du2");
  const s2 = allocString("lf3");
  const got = Number(
    e.wasm_aff_nested_tree_desc(
      2n,
      2n,
      8n,
      BigInt(s1.ptr),
      BigInt(s1.len),
      41n,
      BigInt(s2.ptr),
      BigInt(s2.len),
      52n,
      0n,
      0n,
      0n,
      0n,
      0n,
      0n,
      0n,
    ),
  );
  check(got === 107, `aff nested tree desc two ${got}`);
  console.log(`wasm_aff_nested_tree_desc_two=${got}`);
}
e.wasm_aff_nested_opt_box_some(wnOut);
{
  const got = showWVnOptBoxAt(wnOut);
  check(
    got === "some[box(tone:sound(sn);leaf(7,lf,3,1);1;bx;9,pr)]",
    `aff nested opt box some ${got}`,
  );
  console.log(`wasm_aff_nested_opt_box_some=${got}`);
}
e.wasm_aff_nested_opt_box_none(wnOut);
{
  const got = showWVnOptBoxAt(wnOut);
  check(got === "none", `aff nested opt box none ${got}`);
  console.log(`wasm_aff_nested_opt_box_none=${got}`);
}
{
  const s1 = allocString("op1");
  const s2 = allocString("op2");
  const s3 = allocString("op3");
  const s4 = allocString("op4");
  e.wasm_aff_nested_opt_box_echo(
    wnOut,
    0n,
    2n,
    9n,
    BigInt(s1.ptr),
    BigInt(s1.len),
    3n,
    BigInt(s2.ptr),
    BigInt(s2.len),
    5n,
    1n,
    0n,
    BigInt(s3.ptr),
    BigInt(s3.len),
    7n,
    BigInt(s4.ptr),
    BigInt(s4.len),
  );
  const got = showWVnOptBoxAt(wnOut);
  check(
    got === "some[box(tone:duo(9,op1);leaf(3,op2,5,1);0;op3;7,op4)]",
    `aff nested opt box echo ${got}`,
  );
  console.log(`wasm_aff_nested_opt_box_echo=${got}`);
}
e.wasm_aff_nested_res_tree_ok(wnOut);
{
  const got = showWVnResTreeAt(wnOut);
  check(
    got === "ok[one(box(tone:sound(sn);leaf(7,lf,3,1);1;bx;9,pr))]",
    `aff nested res tree ok ${got}`,
  );
  console.log(`wasm_aff_nested_res_tree_ok=${got}`);
}
e.wasm_aff_nested_res_tree_err(wnOut);
{
  const got = showWVnResTreeAt(wnOut);
  check(
    got === "err[two(tone:duo(5,du);leaf(8,t2,4,0))]",
    `aff nested res tree err ${got}`,
  );
  console.log(`wasm_aff_nested_res_tree_err=${got}`);
}
{
  const s1 = allocString("rt");
  const s2 = allocString("rp");
  e.wasm_aff_nested_res_tree_echo(
    wnOut,
    0n,
    3n,
    BigInt(s1.ptr),
    BigInt(s1.len),
    0n,
    BigInt(s2.ptr),
    BigInt(s2.len),
    0n,
    0n,
    0n,
    0n,
    0n,
    0n,
    0n,
    0n,
    0n,
    0n,
  );
  const got = showWVnResTreeAt(wnOut);
  check(got === "ok[three(rt,0,rp)]", `aff nested res tree echo ${got}`);
  console.log(`wasm_aff_nested_res_tree_echo=${got}`);
}
e.wasm_aff_nested_box_rows_make(wnOut);
{
  const list = readCList(wnOut);
  const got = showWVnBoxRows(list);
  check(
    got === "2:box(tone:sound(sn);leaf(7,lf,3,1);1;bx;9,pr);box(tone:duo(2,db);leaf(1,r2,1,0);0;b2;3,qr)",
    `aff nested box rows make ${got}`,
  );
  console.log(`wasm_aff_nested_box_rows_make=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
{
  const s1 = allocString("h1");
  const s2 = allocString("h2");
  const s3 = allocString("h3");
  const s4 = allocString("h4");
  const rows = allocQwordRows(
    [
      [0, 0, 0, 0, 1, s1.ptr, s1.len, 2, 0, 1, s2.ptr, s2.len, 3, s3.ptr, s3.len],
      [2, 4, s4.ptr, s4.len, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    ],
    15,
  );
  e.wasm_aff_nested_box_rows_echo(wnOut, rows.ptr, BigInt(rows.len));
  const list = readCList(wnOut);
  const got = showWVnBoxRows(list);
  check(
    got === "2:box(tone:silent;leaf(1,h1,2,0);1;h2;3,h3);box(tone:duo(4,h4);leaf(9,,0,0);0;;0,)",
    `aff nested box rows echo ${got}`,
  );
  console.log(`wasm_aff_nested_box_rows_echo=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
{
  const s1 = allocString("oo");
  const s2 = allocString("ot");
  const row0 = [0, 3, s1.ptr, s1.len, 0, s2.ptr, s2.len];
  while (row0.length < 17) row0.push(0);
  const row1 = [1];
  while (row1.length < 17) row1.push(0);
  const rows = allocQwordRows([row0, row1], 17);
  e.wasm_aff_nested_opt_tree_rows_echo(wnOut, rows.ptr, BigInt(rows.len));
  const list = readCList(wnOut);
  const got = showWVnOptTreeRows(list);
  check(
    got === "2:some[three(oo,0,ot)];none",
    `aff nested opt tree rows echo ${got}`,
  );
  console.log(`wasm_aff_nested_opt_tree_rows_echo=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
// D443: affine structural tuple elements accepting affine user structs and
// affine-payload user enums.
function showWVtToneAt(base) {
  const w = readCWordsRow(base, 4);
  if (w[0] === 0) return "tone:silent";
  if (w[0] === 1) return `tone:sound(${wvnRead(w[1], w[2])})`;
  if (w[0] === 2) return `tone:duo(${w[1]},${wvnRead(w[2], w[3])})`;
  return `tone:bad(${w.join(",")})`;
}
function showWVtPairAt(base) {
  const w = readCWordsRow(base, 7);
  const label = wvnRead(w[0], w[1]);
  const tone = showWVtToneAt(base + 24);
  return `pair(${label};${tone})`;
}
function showWVtNestedAt(base) {
  const w = readCWordsRow(base, 6);
  return `nested(${wvnRead(w[0], w[1])},${w[3]},${wvnRead(w[4], w[5])})`;
}
function showWVtOptAt(base) {
  const w = readCWordsRow(base, 8);
  if (w[0] === 0) return `some[${showWVtPairAt(base + 8)}]`;
  return "none";
}
function showWVtResAt(base) {
  const w = readCWordsRow(base, 8);
  if (w[0] === 0) return `ok[${showWVtPairAt(base + 8)}]`;
  const tone = showWVtToneAt(base + 8);
  const text = wvnRead(w[5], w[6]);
  return `err[${tone},${text}]`;
}
function showWVtShelfAt(base) {
  const w = readCWordsRow(base, 9);
  const pair = showWVtPairAt(base);
  const tag = wvnRead(w[7], w[8]);
  return `shelf(${pair};${tag})`;
}
function showWVtWrapAt(base) {
  const w = readCWordsRow(base, 8);
  if (w[0] === 0) return "empty";
  if (w[0] === 1) return `hold(${showWVtPairAt(base + 8)})`;
  return `wrap:bad(${w.join(",")})`;
}
function showWVtPairRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(showWVtPairAt(list.ptr + index * 56));
  }
  return `${list.len}:${rows.join(";")}`;
}
const wtrOut = e.octo_alloc(320n);
{
  const s1 = allocString("lt2");
  const s2 = allocString("du2");
  e.wasm_aff_tuple_label_tone_echo(
    wtrOut,
    BigInt(s1.ptr),
    BigInt(s1.len),
    0n,
    2n,
    6n,
    BigInt(s2.ptr),
    BigInt(s2.len),
  );
  const got = showWVtPairAt(wtrOut);
  check(got === "pair(lt2;tone:duo(6,du2))", `aff tuple echo ${got}`);
  console.log(`wasm_aff_tuple_label_tone_echo=${got}`);
}
e.wasm_aff_tuple_label_tone_make(wtrOut);
{
  const got = showWVtPairAt(wtrOut);
  check(got === "pair(mk;tone:sound(sq))", `aff tuple make ${got}`);
  console.log(`wasm_aff_tuple_label_tone_make=${got}`);
}
{
  const s1 = allocString("xy");
  const s2 = allocString("zz");
  const got = Number(
    e.wasm_aff_tuple_label_tone_desc(
      BigInt(s1.ptr),
      BigInt(s1.len),
      0n,
      2n,
      6n,
      BigInt(s2.ptr),
      BigInt(s2.len),
    ),
  );
  check(got === 14, `aff tuple desc ${got}`);
  console.log(`wasm_aff_tuple_label_tone_desc=${got}`);
}
{
  const s1 = allocString("nl");
  const s2 = allocString("ns");
  e.wasm_aff_tuple_nested_echo(
    wtrOut,
    BigInt(s1.ptr),
    BigInt(s1.len),
    0n,
    42n,
    BigInt(s2.ptr),
    BigInt(s2.len),
  );
  const got = showWVtNestedAt(wtrOut);
  check(got === "nested(nl,42,ns)", `aff tuple nested echo ${got}`);
  console.log(`wasm_aff_tuple_nested_echo=${got}`);
}
e.wasm_aff_tuple_opt_some(wtrOut);
{
  const got = showWVtOptAt(wtrOut);
  check(got === "some[pair(lt;tone:duo(4,td))]", `aff tuple opt some ${got}`);
  console.log(`wasm_aff_tuple_opt_some=${got}`);
}
e.wasm_aff_tuple_opt_none(wtrOut);
{
  const got = showWVtOptAt(wtrOut);
  check(got === "none", `aff tuple opt none ${got}`);
  console.log(`wasm_aff_tuple_opt_none=${got}`);
}
{
  const s1 = allocString("op");
  const s2 = allocString("od");
  e.wasm_aff_tuple_opt_echo(
    wtrOut,
    0n,
    BigInt(s1.ptr),
    BigInt(s1.len),
    0n,
    2n,
    9n,
    BigInt(s2.ptr),
    BigInt(s2.len),
  );
  const got = showWVtOptAt(wtrOut);
  check(got === "some[pair(op;tone:duo(9,od))]", `aff tuple opt echo ${got}`);
  console.log(`wasm_aff_tuple_opt_echo=${got}`);
}
e.wasm_aff_tuple_res_ok(wtrOut);
{
  const got = showWVtResAt(wtrOut);
  check(got === "ok[pair(lt;tone:duo(4,td))]", `aff tuple res ok ${got}`);
  console.log(`wasm_aff_tuple_res_ok=${got}`);
}
e.wasm_aff_tuple_res_err(wtrOut);
{
  const got = showWVtResAt(wtrOut);
  check(got === "err[tone:duo(6,er),es]", `aff tuple res err ${got}`);
  console.log(`wasm_aff_tuple_res_err=${got}`);
}
{
  const s1 = allocString("ek");
  const s2 = allocString("ed");
  e.wasm_aff_tuple_res_echo(
    wtrOut,
    0n,
    BigInt(s1.ptr),
    BigInt(s1.len),
    0n,
    1n,
    BigInt(s2.ptr),
    BigInt(s2.len),
    0n,
  );
  const got = showWVtResAt(wtrOut);
  check(got === "ok[pair(ek;tone:sound(ed))]", `aff tuple res echo ${got}`);
  console.log(`wasm_aff_tuple_res_echo=${got}`);
}
e.wasm_aff_tuple_rows_make(wtrOut);
{
  const list = readCList(wtrOut);
  const got = showWVtPairRows(list);
  check(
    got === "2:pair(a1;tone:silent);pair(b2;tone:duo(3,cs))",
    `aff tuple rows make ${got}`,
  );
  console.log(`wasm_aff_tuple_rows_make=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
{
  const s1 = allocString("h1");
  const s2 = allocString("h2");
  const s3 = allocString("h3");
  const s4 = allocString("h4");
  const rows = allocQwordRows(
    [
      [s1.ptr, s1.len, 0, 1, s2.ptr, s2.len, 0],
      [s3.ptr, s3.len, 0, 2, 5, s4.ptr, s4.len],
    ],
    7,
  );
  e.wasm_aff_tuple_rows_echo(wtrOut, rows.ptr, BigInt(rows.len));
  const list = readCList(wtrOut);
  const got = showWVtPairRows(list);
  check(
    got === "2:pair(h1;tone:sound(h2));pair(h3;tone:duo(5,h4))",
    `aff tuple rows echo ${got}`,
  );
  console.log(`wasm_aff_tuple_rows_echo=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
e.wasm_aff_tuple_shelf_make(wtrOut);
{
  const got = showWVtShelfAt(wtrOut);
  check(got === "shelf(pair(lt;tone:duo(4,td));sg)", `aff tuple shelf make ${got}`);
  console.log(`wasm_aff_tuple_shelf_make=${got}`);
}
{
  const s1 = allocString("sl");
  const s2 = allocString("sd");
  const s3 = allocString("st");
  e.wasm_aff_tuple_shelf_echo(
    wtrOut,
    BigInt(s1.ptr),
    BigInt(s1.len),
    0n,
    2n,
    8n,
    BigInt(s2.ptr),
    BigInt(s2.len),
    BigInt(s3.ptr),
    BigInt(s3.len),
  );
  const got = showWVtShelfAt(wtrOut);
  check(
    got === "shelf(pair(sl;tone:duo(8,sd));st)",
    `aff tuple shelf echo ${got}`,
  );
  console.log(`wasm_aff_tuple_shelf_echo=${got}`);
}
e.wasm_aff_tuple_wrap_make(wtrOut);
{
  const got = showWVtWrapAt(wtrOut);
  check(got === "hold(pair(wp;tone:sound(ws)))", `aff tuple wrap make ${got}`);
  console.log(`wasm_aff_tuple_wrap_make=${got}`);
}
{
  const s1 = allocString("wl");
  const s2 = allocString("wd");
  e.wasm_aff_tuple_wrap_echo(
    wtrOut,
    1n,
    BigInt(s1.ptr),
    BigInt(s1.len),
    0n,
    2n,
    7n,
    BigInt(s2.ptr),
    BigInt(s2.len),
  );
  const got = showWVtWrapAt(wtrOut);
  check(got === "hold(pair(wl;tone:duo(7,wd)))", `aff tuple wrap echo ${got}`);
  console.log(`wasm_aff_tuple_wrap_echo=${got}`);
}
{
  e.wasm_aff_tuple_wrap_echo(
    wtrOut,
    0n,
    0n,
    0n,
    0n,
    0n,
    0n,
    0n,
    0n,
  );
  const got = showWVtWrapAt(wtrOut);
  check(got === "empty", `aff tuple wrap empty ${got}`);
  console.log(`wasm_aff_tuple_wrap_empty=${got}`);
}
// D444: scalar-payload user enums admissible inside affine user structs,
// affine-payload user enums, and affine structural tuples.
function showWAsfFlagAt(base) {
  const w = readCWordsRow(base, 3);
  if (w[0] === 0) return "flag:off";
  if (w[0] === 1) return `flag:one(${w[1]})`;
  if (w[0] === 2) return `flag:two(${w[1]},${w[2]})`;
  return `flag:bad(${w.join(",")})`;
}
function showWAsfSlotAt(base) {
  const w = readCWordsRow(base, 5);
  const flag = showWAsfFlagAt(base);
  const tag = wvnRead(w[3], w[4]);
  return `slot(${flag};${tag})`;
}
function showWAsfChoiceAt(base) {
  const w = readCWordsRow(base, 6);
  if (w[0] === 0) return "blank";
  if (w[0] === 1) {
    const flag = showWAsfFlagAt(base + 8);
    const text = wvnRead(w[4], w[5]);
    return `pick(${flag};${text})`;
  }
  return `choice:bad(${w.join(",")})`;
}
function showWAsfTupleAt(base) {
  const w = readCWordsRow(base, 6);
  const flag = showWAsfFlagAt(base);
  return `tuple(${flag},${w[3]},${wvnRead(w[4], w[5])})`;
}
function showWAsfOptAt(base) {
  const w = readCWordsRow(base, 7);
  if (w[0] === 0) return `some[${showWAsfTupleAt(base + 8)}]`;
  return "none";
}
function showWAsfRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    const base = list.ptr + index * 40;
    const w = readCWordsRow(base, 5);
    rows.push(`row(${showWAsfFlagAt(base)};${wvnRead(w[3], w[4])})`);
  }
  return `${list.len}:${rows.join(";")}`;
}
e.wasm_aff_scalar_enum_slot_make(wtrOut);
{
  const got = showWAsfSlotAt(wtrOut);
  check(got === "slot(flag:two(3,4);sk)", `aff scalar enum slot make ${got}`);
  console.log(`wasm_aff_scalar_enum_slot_make=${got}`);
}
{
  const s1 = allocString("ek");
  e.wasm_aff_scalar_enum_slot_echo(
    wtrOut,
    2n,
    8n,
    9n,
    BigInt(s1.ptr),
    BigInt(s1.len),
  );
  const got = showWAsfSlotAt(wtrOut);
  check(got === "slot(flag:two(8,9);ek)", `aff scalar enum slot echo ${got}`);
  console.log(`wasm_aff_scalar_enum_slot_echo=${got}`);
}
{
  const s1 = allocString("eh");
  const got = Number(
    e.wasm_aff_scalar_enum_slot_desc(
      1n,
      4n,
      0n,
      BigInt(s1.ptr),
      BigInt(s1.len),
    ),
  );
  check(got === 6, `aff scalar enum slot desc ${got}`);
  console.log(`wasm_aff_scalar_enum_slot_desc=${got}`);
}
{
  const s1 = allocString("nz");
  e.wasm_aff_scalar_enum_slot_echo(
    wtrOut,
    9n,
    6n,
    7n,
    BigInt(s1.ptr),
    BigInt(s1.len),
  );
  const got = showWAsfSlotAt(wtrOut);
  check(got === "slot(flag:two(6,7);nz)", `aff scalar enum slot norm ${got}`);
  console.log(`wasm_aff_scalar_enum_slot_norm=${got}`);
}
e.wasm_aff_scalar_enum_choice_make(wtrOut);
{
  const got = showWAsfChoiceAt(wtrOut);
  check(got === "pick(flag:one(5);ck)", `aff scalar enum choice make ${got}`);
  console.log(`wasm_aff_scalar_enum_choice_make=${got}`);
}
{
  const s1 = allocString("cp");
  e.wasm_aff_scalar_enum_choice_echo(
    wtrOut,
    1n,
    0n,
    0n,
    0n,
    BigInt(s1.ptr),
    BigInt(s1.len),
  );
  const got = showWAsfChoiceAt(wtrOut);
  check(got === "pick(flag:off;cp)", `aff scalar enum choice echo ${got}`);
  console.log(`wasm_aff_scalar_enum_choice_echo=${got}`);
}
{
  e.wasm_aff_scalar_enum_choice_echo(
    wtrOut,
    0n,
    0n,
    0n,
    0n,
    0n,
    0n,
  );
  const got = showWAsfChoiceAt(wtrOut);
  check(got === "blank", `aff scalar enum choice blank ${got}`);
  console.log(`wasm_aff_scalar_enum_choice_blank=${got}`);
}
e.wasm_aff_scalar_enum_tuple_make(wtrOut);
{
  const got = showWAsfTupleAt(wtrOut);
  check(got === "tuple(flag:two(2,6),9,tk)", `aff scalar enum tuple make ${got}`);
  console.log(`wasm_aff_scalar_enum_tuple_make=${got}`);
}
{
  const s1 = allocString("tx");
  e.wasm_aff_scalar_enum_tuple_echo(
    wtrOut,
    2n,
    4n,
    5n,
    7n,
    BigInt(s1.ptr),
    BigInt(s1.len),
  );
  const got = showWAsfTupleAt(wtrOut);
  check(got === "tuple(flag:two(4,5),7,tx)", `aff scalar enum tuple echo ${got}`);
  console.log(`wasm_aff_scalar_enum_tuple_echo=${got}`);
}
e.wasm_aff_scalar_enum_opt_some(wtrOut);
{
  const got = showWAsfOptAt(wtrOut);
  check(got === "some[tuple(flag:one(7),4,ok)]", `aff scalar enum opt some ${got}`);
  console.log(`wasm_aff_scalar_enum_opt_some=${got}`);
}
e.wasm_aff_scalar_enum_opt_none(wtrOut);
{
  const got = showWAsfOptAt(wtrOut);
  check(got === "none", `aff scalar enum opt none ${got}`);
  console.log(`wasm_aff_scalar_enum_opt_none=${got}`);
}
{
  const s1 = allocString("oe");
  e.wasm_aff_scalar_enum_opt_echo(
    wtrOut,
    0n,
    1n,
    7n,
    0n,
    4n,
    BigInt(s1.ptr),
    BigInt(s1.len),
  );
  const got = showWAsfOptAt(wtrOut);
  check(got === "some[tuple(flag:one(7),4,oe)]", `aff scalar enum opt echo ${got}`);
  console.log(`wasm_aff_scalar_enum_opt_echo=${got}`);
}
e.wasm_aff_scalar_enum_rows_make(wtrOut);
{
  const list = readCList(wtrOut);
  const got = showWAsfRows(list);
  check(
    got === "2:row(flag:off;r0);row(flag:two(1,2);r1)",
    `aff scalar enum rows make ${got}`,
  );
  console.log(`wasm_aff_scalar_enum_rows_make=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
{
  const s1 = allocString("h0");
  const s2 = allocString("h1");
  const rows = allocQwordRows(
    [
      [0, 0, 0, s1.ptr, s1.len],
      [2, 5, 6, s2.ptr, s2.len],
    ],
    5,
  );
  e.wasm_aff_scalar_enum_rows_echo(wtrOut, rows.ptr, BigInt(rows.len));
  const list = readCList(wtrOut);
  const got = showWAsfRows(list);
  check(
    got === "2:row(flag:off;h0);row(flag:two(5,6);h1)",
    `aff scalar enum rows echo ${got}`,
  );
  console.log(`wasm_aff_scalar_enum_rows_echo=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
e.octo_free(wtrOut);

// D445: fixed-width scalar vectors as elements of scalar structural tuples
// in C-ABI positions (standalone, Option/Result payloads and list rows).
function showWAsStvT3At(base) {
  const w = readCWordsRow(base, 3);
  return `t3(vec:${w[0]},${w[1]};${w[2]})`;
}
function showWAsStvT4At(base) {
  const w = readCWordsRow(base, 4);
  return `t4(${w[0]};vec:${w[1]},${w[2]},${w[3]})`;
}
function showWAsStvNestedAt(base) {
  const w = readCWordsRow(base, 5);
  return `nested(vec:${w[0]},${w[1]};${w[2]};vec:${w[3]},${w[4]})`;
}
function showWAsStvOptAt(base) {
  const w = readCWordsRow(base, 4);
  if (w[0] === 0) return `some[${showWAsStvT3At(base + 8)}]`;
  return "none";
}
function showWAsStvResAt(base) {
  const w = readCWordsRow(base, 5);
  if (w[0] === 0) return `ok[${showWAsStvT3At(base + 8)}]`;
  return `err[${showWAsStvT4At(base + 8)}]`;
}
function showWAsStvRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(showWAsStvT3At(list.ptr + index * 24));
  }
  return `${list.len}:${rows.join(";")}`;
}
const stvOut = e.octo_alloc(64n);
e.wasm_scalar_tuple_vec_t3_make(stvOut);
{
  const got = showWAsStvT3At(stvOut);
  check(got === "t3(vec:4,5;9)", `scalar tuple vec t3 make ${got}`);
  console.log(`wasm_scalar_tuple_vec_t3_make=${got}`);
}
e.wasm_scalar_tuple_vec_t3_echo(stvOut, 7n, -2n, 11n);
{
  const got = showWAsStvT3At(stvOut);
  check(got === "t3(vec:7,-2;11)", `scalar tuple vec t3 echo ${got}`);
  console.log(`wasm_scalar_tuple_vec_t3_echo=${got}`);
}
e.wasm_scalar_tuple_vec_t4_make(stvOut);
{
  const got = showWAsStvT4At(stvOut);
  check(got === "t4(1;vec:1,0,1)", `scalar tuple vec t4 make ${got}`);
  console.log(`wasm_scalar_tuple_vec_t4_make=${got}`);
}
e.wasm_scalar_tuple_vec_t4_echo(stvOut, 5n, 0n, 2n, 9n);
{
  const got = showWAsStvT4At(stvOut);
  check(got === "t4(1;vec:0,1,1)", `scalar tuple vec t4 norm ${got}`);
  console.log(`wasm_scalar_tuple_vec_t4_norm=${got}`);
}
e.wasm_scalar_tuple_vec_nested_make(stvOut);
{
  const got = showWAsStvNestedAt(stvOut);
  check(got === "nested(vec:6,7;1;vec:1,0)", `scalar tuple vec nested make ${got}`);
  console.log(`wasm_scalar_tuple_vec_nested_make=${got}`);
}
e.wasm_scalar_tuple_vec_nested_echo(stvOut, 0n, 0n, 7n, 3n, 8n);
{
  const got = showWAsStvNestedAt(stvOut);
  check(got === "nested(vec:0,0;1;vec:1,1)", `scalar tuple vec nested norm ${got}`);
  console.log(`wasm_scalar_tuple_vec_nested_norm=${got}`);
}
e.wasm_scalar_tuple_vec_opt_make(stvOut);
{
  const got = showWAsStvOptAt(stvOut);
  check(got === "some[t3(vec:3,8;5)]", `scalar tuple vec opt make ${got}`);
  console.log(`wasm_scalar_tuple_vec_opt_make=${got}`);
}
e.wasm_scalar_tuple_vec_opt_none(stvOut);
{
  const got = showWAsStvOptAt(stvOut);
  check(got === "none", `scalar tuple vec opt none ${got}`);
  console.log(`wasm_scalar_tuple_vec_opt_none=${got}`);
}
e.wasm_scalar_tuple_vec_opt_echo(stvOut, 0n, 6n, 7n, 8n);
{
  const got = showWAsStvOptAt(stvOut);
  check(got === "some[t3(vec:6,7;8)]", `scalar tuple vec opt echo ${got}`);
  console.log(`wasm_scalar_tuple_vec_opt_echo=${got}`);
}
e.wasm_scalar_tuple_vec_opt_echo(stvOut, 1n, 0n, 0n, 0n);
{
  const got = showWAsStvOptAt(stvOut);
  check(got === "none", `scalar tuple vec opt echo none ${got}`);
  console.log(`wasm_scalar_tuple_vec_opt_echo_none=${got}`);
}
e.wasm_scalar_tuple_vec_res_ok(stvOut);
{
  const got = showWAsStvResAt(stvOut);
  check(got === "ok[t3(vec:2,6;4)]", `scalar tuple vec res ok ${got}`);
  console.log(`wasm_scalar_tuple_vec_res_ok=${got}`);
}
e.wasm_scalar_tuple_vec_res_err(stvOut);
{
  const got = showWAsStvResAt(stvOut);
  check(got === "err[t4(0;vec:0,1,0)]", `scalar tuple vec res err ${got}`);
  console.log(`wasm_scalar_tuple_vec_res_err=${got}`);
}
e.wasm_scalar_tuple_vec_res_echo(stvOut, 0n, 9n, -2n, 3n, 99n);
{
  const got = showWAsStvResAt(stvOut);
  check(got === "ok[t3(vec:9,-2;3)]", `scalar tuple vec res echo ok ${got}`);
  console.log(`wasm_scalar_tuple_vec_res_echo_ok=${got}`);
}
e.wasm_scalar_tuple_vec_res_echo(stvOut, 1n, 5n, 2n, 9n, 7n);
{
  const got = showWAsStvResAt(stvOut);
  check(got === "err[t4(1;vec:1,1,1)]", `scalar tuple vec res echo err norm ${got}`);
  console.log(`wasm_scalar_tuple_vec_res_echo_err_norm=${got}`);
}
e.wasm_scalar_tuple_vec_rows_make(stvOut);
{
  const list = readCList(stvOut);
  const got = showWAsStvRows(list);
  check(got === "2:t3(vec:1,2;3);t3(vec:4,5;6)", `scalar tuple vec rows make ${got}`);
  console.log(`wasm_scalar_tuple_vec_rows_make=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
{
  const rows = allocQwordRows([[7, 8, 9], [0, 0, 0]], 3);
  e.wasm_scalar_tuple_vec_rows_echo(stvOut, rows.ptr, BigInt(rows.len));
  const list = readCList(stvOut);
  const got = showWAsStvRows(list);
  check(got === "2:t3(vec:7,8;9);t3(vec:0,0;0)", `scalar tuple vec rows echo ${got}`);
  console.log(`wasm_scalar_tuple_vec_rows_echo=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
e.octo_free(stvOut);


e.octo_free(wnOut);

e.octo_free(nsOut);


e.octo_free(nnOut);

e.octo_free(mfOut);

e.octo_runtime_finish();
console.log("wasm_finish=ok");

let trapped = false;
try {
  e.wasm_overflow(9223372036854775807n);
} catch (error) {
  trapped = error instanceof WebAssembly.RuntimeError;
}
check(trapped, "overflow did not trap with RuntimeError");
console.log("wasm_overflow=trap");

// D446: scalar user structs as elements of scalar structural tuples in
// C-ABI positions (standalone, Option/Result payloads and list rows).
function showWAsTsT3At(base) {
  const w = readCWordsRow(base, 3);
  return `t3(${w[0]},${w[1]};${w[2]})`;
}
function showWAsTsT5At(base) {
  const w = readCWordsRow(base, 5);
  return `t5(${w[0]},${w[1]};vec:${w[2]},${w[3]};${w[4]})`;
}
function showWAsTsOptAt(base) {
  const w = readCWordsRow(base, 4);
  if (w[0] === 0) return `some[${showWAsTsT3At(base + 8)}]`;
  return "none";
}
function showWAsTsResAt(base) {
  const w = readCWordsRow(base, 6);
  if (w[0] === 0) return `ok[${showWAsTsT3At(base + 8)}]`;
  return `err[${showWAsTsT5At(base + 8)}]`;
}
function showWAsTsRows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(showWAsTsT3At(list.ptr + index * 24));
  }
  return `${list.len}:${rows.join(";")}`;
}
const tsOut = e.octo_alloc(64n);
e.wasm_scalar_tuple_struct_t3_make(tsOut);
{
  const got = showWAsTsT3At(tsOut);
  check(got === "t3(4,1;9)", `scalar tuple struct t3 make ${got}`);
  console.log(`wasm_scalar_tuple_struct_t3_make=${got}`);
}
e.wasm_scalar_tuple_struct_t3_echo(tsOut, 7n, 0n, 11n);
{
  const got = showWAsTsT3At(tsOut);
  check(got === "t3(7,0;11)", `scalar tuple struct t3 echo ${got}`);
  console.log(`wasm_scalar_tuple_struct_t3_echo=${got}`);
}
{
  const got = Number(e.wasm_scalar_tuple_struct_t3_desc(4n, 1n, 9n));
  check(got === 13, `scalar tuple struct t3 desc ${got}`);
  console.log(`wasm_scalar_tuple_struct_t3_desc=${got}`);
}
e.wasm_scalar_tuple_struct_t5_make(tsOut);
{
  const got = showWAsTsT5At(tsOut);
  check(got === "t5(2,0;vec:1,1;1)", `scalar tuple struct t5 make ${got}`);
  console.log(`wasm_scalar_tuple_struct_t5_make=${got}`);
}
e.wasm_scalar_tuple_struct_t5_echo(tsOut, 6n, 1n, 0n, 1n, 0n);
{
  const got = showWAsTsT5At(tsOut);
  check(got === "t5(6,1;vec:0,1;0)", `scalar tuple struct t5 echo ${got}`);
  console.log(`wasm_scalar_tuple_struct_t5_echo=${got}`);
}
{
  const got = Number(e.wasm_scalar_tuple_struct_t5_desc(6n, 1n, 0n, 1n, 1n));
  check(got === 8, `scalar tuple struct t5 desc ${got}`);
  console.log(`wasm_scalar_tuple_struct_t5_desc=${got}`);
}
e.wasm_scalar_tuple_struct_opt_some(tsOut);
{
  const got = showWAsTsOptAt(tsOut);
  check(got === "some[t3(3,1;7)]", `scalar tuple struct opt some ${got}`);
  console.log(`wasm_scalar_tuple_struct_opt_some=${got}`);
}
e.wasm_scalar_tuple_struct_opt_none(tsOut);
{
  const got = showWAsTsOptAt(tsOut);
  check(got === "none", `scalar tuple struct opt none ${got}`);
  console.log(`wasm_scalar_tuple_struct_opt_none=${got}`);
}
e.wasm_scalar_tuple_struct_opt_echo(tsOut, 0n, 5n, 1n, 6n);
{
  const got = showWAsTsOptAt(tsOut);
  check(got === "some[t3(5,1;6)]", `scalar tuple struct opt echo some ${got}`);
  console.log(`wasm_scalar_tuple_struct_opt_echo_some=${got}`);
}
e.wasm_scalar_tuple_struct_opt_echo(tsOut, 1n, 0n, 0n, 0n);
{
  const got = showWAsTsOptAt(tsOut);
  check(got === "none", `scalar tuple struct opt echo none ${got}`);
  console.log(`wasm_scalar_tuple_struct_opt_echo_none=${got}`);
}
e.wasm_scalar_tuple_struct_res_ok(tsOut);
{
  const got = showWAsTsResAt(tsOut);
  check(got === "ok[t3(5,0;8)]", `scalar tuple struct res ok ${got}`);
  console.log(`wasm_scalar_tuple_struct_res_ok=${got}`);
}
e.wasm_scalar_tuple_struct_res_err(tsOut);
{
  const got = showWAsTsResAt(tsOut);
  check(got === "err[t5(1,1;vec:0,1;0)]", `scalar tuple struct res err ${got}`);
  console.log(`wasm_scalar_tuple_struct_res_err=${got}`);
}
e.wasm_scalar_tuple_struct_res_echo(tsOut, 0n, 2n, 0n, 4n, 0n, 0n);
{
  const got = showWAsTsResAt(tsOut);
  check(got === "ok[t3(2,0;4)]", `scalar tuple struct res echo ok ${got}`);
  console.log(`wasm_scalar_tuple_struct_res_echo_ok=${got}`);
}
e.wasm_scalar_tuple_struct_res_echo(tsOut, 1n, 3n, 1n, 1n, 0n, 1n);
{
  const got = showWAsTsResAt(tsOut);
  check(got === "err[t5(3,1;vec:1,0;1)]", `scalar tuple struct res echo err ${got}`);
  console.log(`wasm_scalar_tuple_struct_res_echo_err=${got}`);
}
e.wasm_scalar_tuple_struct_rows_make(tsOut);
{
  const list = readCList(tsOut);
  const got = showWAsTsRows(list);
  check(got === "2:t3(1,1;11);t3(2,0;12)", `scalar tuple struct rows make ${got}`);
  console.log(`wasm_scalar_tuple_struct_rows_make=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
{
  const rows = allocQwordRows(
    [
      [2, 0, 17],
      [0, 9, 19],
    ],
    3,
  );
  e.wasm_scalar_tuple_struct_rows_echo(tsOut, rows.ptr, BigInt(rows.len));
  const list = readCList(tsOut);
  const got = showWAsTsRows(list);
  check(got === "2:t3(2,0;17);t3(0,1;19)", `scalar tuple struct rows echo ${got}`);
  console.log(`wasm_scalar_tuple_struct_rows_echo=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
e.octo_free(tsOut);

// D447: scalar-payload user enums embedded in scalar user structs, scalar
// structural tuples, and user enum variant fields in C-ABI positions.
function showWAsETinyWord(w) {
  if (w === 0) return "a";
  if (w === 1) return "b";
  return `bad(${w})`;
}
function showWAsESmallAt(base) {
  const w = readCWordsRow(base, 3);
  if (w[0] === 0) return "none";
  if (w[0] === 1) return `one(${w[1]})`;
  if (w[0] === 2) return `two(${w[1]},${w[2]})`;
  return `bad(${w.join(",")})`;
}
function showWAsEPairAt(base) {
  const w = readCWordsRow(base, 2);
  return `pair(${showWAsETinyWord(w[0])},${w[1]})`;
}
function showWAsEHolderAt(base) {
  const w = readCWordsRow(base, 4);
  return `holder(${showWAsESmallAt(base)},${w[3]})`;
}
function showWAsESmallTupleAt(base) {
  const w = readCWordsRow(base, 4);
  return `smalltuple(${showWAsESmallAt(base)},${w[3]})`;
}
function showWAsETinyTupleAt(base) {
  const w = readCWordsRow(base, 2);
  return `tinytuple(${showWAsETinyWord(w[0])},${w[1]})`;
}
function showWAsETinyBoolAt(base) {
  const w = readCWordsRow(base, 2);
  return `tinybool(${showWAsETinyWord(w[0])},${w[1]})`;
}
function showWAsEWrapAt(base) {
  const w = readCWordsRow(base, 2);
  if (w[0] === 0) return "wrap:empty";
  if (w[0] === 1) return `wrap:one(${showWAsETinyWord(w[1])})`;
  return `wrap:bad(${w.join(",")})`;
}
function showWAsEOptTinyAt(base) {
  const w = readCWordsRow(base, 3);
  if (w[0] === 0) return `some[${showWAsETinyTupleAt(base + 8)}]`;
  return "none";
}
function showWAsEResSmallAt(base) {
  const w = readCWordsRow(base, 5);
  if (w[0] === 0) return `ok[${showWAsESmallTupleAt(base + 8)}]`;
  if (w[0] === 1) return `err[${showWAsETinyTupleAt(base + 8)}]`;
  return `res:bad(${w.join(",")})`;
}
function showWAsEOptPairAt(base) {
  const w = readCWordsRow(base, 3);
  if (w[0] === 0) return `some[${showWAsEPairAt(base + 8)}]`;
  return "none";
}
function showWAsERows(list) {
  const rows = [];
  for (let index = 0; index < list.len; index += 1) {
    rows.push(showWAsESmallTupleAt(list.ptr + index * 32));
  }
  return `${list.len}:${rows.join(";")}`;
}
const seeOut = e.octo_alloc(64n);
e.wasm_scalar_enum_embed_pair_make(seeOut);
{
  const got = showWAsEPairAt(seeOut);
  check(got === "pair(b,3)", `scalar enum embed pair make ${got}`);
  console.log(`wasm_scalar_enum_embed_pair_make=${got}`);
}
e.wasm_scalar_enum_embed_pair_echo(seeOut, 9n, 5n);
{
  const got = showWAsEPairAt(seeOut);
  check(got === "pair(b,5)", `scalar enum embed pair echo norm ${got}`);
  console.log(`wasm_scalar_enum_embed_pair_echo_norm=${got}`);
}
e.wasm_scalar_enum_embed_pair_echo(seeOut, 0n, 8n);
{
  const got = showWAsEPairAt(seeOut);
  check(got === "pair(a,8)", `scalar enum embed pair echo ${got}`);
  console.log(`wasm_scalar_enum_embed_pair_echo=${got}`);
}
{
  const got = Number(e.wasm_scalar_enum_embed_pair_desc(1n, 7n));
  check(got === 107, `scalar enum embed pair desc ${got}`);
  console.log(`wasm_scalar_enum_embed_pair_desc=${got}`);
}
e.wasm_scalar_enum_embed_holder_make(seeOut);
{
  const got = showWAsEHolderAt(seeOut);
  check(got === "holder(two(1,4),5)", `scalar enum embed holder make ${got}`);
  console.log(`wasm_scalar_enum_embed_holder_make=${got}`);
}
e.wasm_scalar_enum_embed_holder_echo(seeOut, 2n, 5n, 9n, 6n);
{
  const got = showWAsEHolderAt(seeOut);
  check(got === "holder(two(1,9),6)", `scalar enum embed holder echo ${got}`);
  console.log(`wasm_scalar_enum_embed_holder_echo=${got}`);
}
{
  const got = Number(e.wasm_scalar_enum_embed_holder_desc(1n, 8n, 0n, 2n));
  check(got === 10, `scalar enum embed holder desc ${got}`);
  console.log(`wasm_scalar_enum_embed_holder_desc=${got}`);
}
e.wasm_scalar_enum_embed_small_tuple_make(seeOut);
{
  const got = showWAsESmallTupleAt(seeOut);
  check(got === "smalltuple(two(0,6),7)", `scalar enum embed small tuple make ${got}`);
  console.log(`wasm_scalar_enum_embed_small_tuple_make=${got}`);
}
e.wasm_scalar_enum_embed_small_tuple_echo(seeOut, 2n, 3n, 4n, 5n);
{
  const got = showWAsESmallTupleAt(seeOut);
  check(got === "smalltuple(two(1,4),5)", `scalar enum embed small tuple echo ${got}`);
  console.log(`wasm_scalar_enum_embed_small_tuple_echo=${got}`);
}
{
  const got = Number(e.wasm_scalar_enum_embed_small_tuple_desc(0n, 0n, 0n, 4n));
  check(got === 4, `scalar enum embed small tuple desc ${got}`);
  console.log(`wasm_scalar_enum_embed_small_tuple_desc=${got}`);
}
e.wasm_scalar_enum_embed_tiny_tuple_echo(seeOut, 1n, 6n);
{
  const got = showWAsETinyTupleAt(seeOut);
  check(got === "tinytuple(b,6)", `scalar enum embed tiny tuple echo ${got}`);
  console.log(`wasm_scalar_enum_embed_tiny_tuple_echo=${got}`);
}
e.wasm_scalar_enum_embed_tiny_tuple_echo(seeOut, 7n, 3n);
{
  const got = showWAsETinyTupleAt(seeOut);
  check(got === "tinytuple(b,3)", `scalar enum embed tiny tuple norm ${got}`);
  console.log(`wasm_scalar_enum_embed_tiny_tuple_norm=${got}`);
}
e.wasm_scalar_enum_embed_tiny_bool_echo(seeOut, 0n, 9n);
{
  const got = showWAsETinyBoolAt(seeOut);
  check(got === "tinybool(a,1)", `scalar enum embed tiny bool ${got}`);
  console.log(`wasm_scalar_enum_embed_tiny_bool_echo=${got}`);
}
e.wasm_scalar_enum_embed_wrap_make(seeOut);
{
  const got = showWAsEWrapAt(seeOut);
  check(got === "wrap:one(b)", `scalar enum embed wrap make ${got}`);
  console.log(`wasm_scalar_enum_embed_wrap_make=${got}`);
}
e.wasm_scalar_enum_embed_wrap_echo(seeOut, 1n, 9n);
{
  const got = showWAsEWrapAt(seeOut);
  check(got === "wrap:one(b)", `scalar enum embed wrap echo norm ${got}`);
  console.log(`wasm_scalar_enum_embed_wrap_echo_norm=${got}`);
}
e.wasm_scalar_enum_embed_wrap_echo(seeOut, 0n, 0n);
{
  const got = showWAsEWrapAt(seeOut);
  check(got === "wrap:empty", `scalar enum embed wrap echo ${got}`);
  console.log(`wasm_scalar_enum_embed_wrap_echo=${got}`);
}
e.wasm_scalar_enum_embed_wrap_echo(seeOut, 5n, 7n);
{
  const got = showWAsEWrapAt(seeOut);
  check(got === "wrap:one(b)", `scalar enum embed wrap echo tag norm ${got}`);
  console.log(`wasm_scalar_enum_embed_wrap_norm=${got}`);
}
e.wasm_scalar_enum_embed_opt_tiny_some(seeOut);
{
  const got = showWAsEOptTinyAt(seeOut);
  check(got === "some[tinytuple(b,9)]", `scalar enum embed opt tiny some ${got}`);
  console.log(`wasm_scalar_enum_embed_opt_tiny_some=${got}`);
}
e.wasm_scalar_enum_embed_opt_tiny_echo(seeOut, 0n, 9n, 4n);
{
  const got = showWAsEOptTinyAt(seeOut);
  check(got === "some[tinytuple(b,4)]", `scalar enum embed opt tiny echo ${got}`);
  console.log(`wasm_scalar_enum_embed_opt_tiny_echo=${got}`);
}
e.wasm_scalar_enum_embed_opt_tiny_echo(seeOut, 1n, 0n, 0n);
{
  const got = showWAsEOptTinyAt(seeOut);
  check(got === "none", `scalar enum embed opt tiny none ${got}`);
  console.log(`wasm_scalar_enum_embed_opt_tiny_none=${got}`);
}
e.wasm_scalar_enum_embed_res_small_ok(seeOut);
{
  const got = showWAsEResSmallAt(seeOut);
  check(got === "ok[smalltuple(one(8),1)]", `scalar enum embed res small ok ${got}`);
  console.log(`wasm_scalar_enum_embed_res_small_ok=${got}`);
}
e.wasm_scalar_enum_embed_res_small_err(seeOut);
{
  const got = showWAsEResSmallAt(seeOut);
  check(got === "err[tinytuple(b,2)]", `scalar enum embed res small err ${got}`);
  console.log(`wasm_scalar_enum_embed_res_small_err=${got}`);
}
e.wasm_scalar_enum_embed_res_small_echo(seeOut, 0n, 2n, 5n, 9n, 7n);
{
  const got = showWAsEResSmallAt(seeOut);
  check(got === "ok[smalltuple(two(1,9),7)]", `scalar enum embed res small echo ok ${got}`);
  console.log(`wasm_scalar_enum_embed_res_small_echo_ok=${got}`);
}
e.wasm_scalar_enum_embed_res_small_echo(seeOut, 1n, 9n, 3n, 0n, 0n);
{
  const got = showWAsEResSmallAt(seeOut);
  check(got === "err[tinytuple(b,3)]", `scalar enum embed res small echo err ${got}`);
  console.log(`wasm_scalar_enum_embed_res_small_echo_err=${got}`);
}
e.wasm_scalar_enum_embed_opt_pair_echo(seeOut, 0n, 1n, 4n);
{
  const got = showWAsEOptPairAt(seeOut);
  check(got === "some[pair(b,4)]", `scalar enum embed opt pair echo ${got}`);
  console.log(`wasm_scalar_enum_embed_opt_pair_echo=${got}`);
}
e.wasm_scalar_enum_embed_opt_pair_echo(seeOut, 1n, 1n, 4n);
{
  const got = showWAsEOptPairAt(seeOut);
  check(got === "none", `scalar enum embed opt pair none ${got}`);
  console.log(`wasm_scalar_enum_embed_opt_pair_none=${got}`);
}
e.wasm_scalar_enum_embed_rows_make(seeOut);
{
  const list = readCList(seeOut);
  const got = showWAsERows(list);
  check(got === "2:smalltuple(none,11);smalltuple(two(1,12),13)", `scalar enum embed rows make ${got}`);
  console.log(`wasm_scalar_enum_embed_rows_make=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
{
  const rows = allocQwordRows(
    [
      [2, 4, 8, 17],
      [1, 9, 0, 18],
    ],
    4,
  );
  e.wasm_scalar_enum_embed_rows_echo(seeOut, rows.ptr, BigInt(rows.len));
  const list = readCList(seeOut);
  const got = showWAsERows(list);
  check(got === "2:smalltuple(two(1,8),17);smalltuple(one(9),18)", `scalar enum embed rows echo ${got}`);
  console.log(`wasm_scalar_enum_embed_rows_echo=${got}`);
  if (list.ptr) e.octo_free(list.ptr);
}
e.octo_free(seeOut);
