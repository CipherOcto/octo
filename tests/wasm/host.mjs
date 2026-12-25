// Node host for the freestanding wasm32 snake module (D029).
// Instantiates with zero imports and exercises the C ABI from JS:
// - Int <-> i64 (JS BigInt), Bool <-> i32 (JS number)
// - Str params are CStr byval flattened to (ptr i32, len i64)
// - Str returns use a caller-provided 16-byte CStr out buffer (sret):
//   pointer at offset 0 (i32), length at offset 8 (i64, little-endian)
// - returned Str buffers are caller-owned and freed with snake_free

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

function check(condition, what) {
  if (!condition) {
    throw new Error(`check failed: ${what}`);
  }
}

for (const name of [
  "memory",
  "snake_alloc",
  "snake_free",
  "snake_runtime_finish",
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
  const ptr = e.snake_alloc(BigInt(encoded.length));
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

console.log(`wasm_add=${e.wasm_add(20n, 22n)}`);
console.log(`wasm_flag=${e.wasm_flag(1)}${e.wasm_flag(0)}`);

const input = allocString("snake");
const out = e.snake_alloc(16n);
e.wasm_greet(out, input.ptr, BigInt(input.len));
const greeting = readCStr(out);
check(greeting.text === "hello snake", `greet text ${greeting.text}`);
console.log(`wasm_greet=${greeting.text}`);
e.snake_free(greeting.ptr);
e.snake_free(input.ptr);
e.snake_free(out);

const litOut = e.snake_alloc(16n);
e.wasm_lit(litOut);
const literal = readCStr(litOut);
check(literal.text === "literal", `literal text ${literal.text}`);
console.log(`wasm_lit=${literal.text}`);
e.snake_free(literal.ptr);
e.snake_free(litOut);

const left = allocString("same");
const right = allocString("same");
const other = allocString("diff");
const equal = e.wasm_eq(left.ptr, BigInt(left.len), right.ptr, BigInt(right.len));
const unequal = e.wasm_eq(left.ptr, BigInt(left.len), other.ptr, BigInt(other.len));
check(equal === 1 && unequal === 0, `eq ${equal}/${unequal}`);
console.log(`wasm_eq=${equal}${unequal}`);
e.snake_free(left.ptr);
e.snake_free(right.ptr);
e.snake_free(other.ptr);

const beforeGrow = e.memory.buffer.byteLength;
const big = e.snake_alloc(1048576n);
const afterGrow = e.memory.buffer.byteLength;
check(afterGrow >= beforeGrow + 1048576, `memory did not grow: ${beforeGrow} -> ${afterGrow}`);
const bigBytes = new Uint8Array(e.memory.buffer, big, 1048576);
bigBytes[0] = 7;
bigBytes[1048575] = 9;
check(bigBytes[0] === 7 && bigBytes[1048575] === 9, "growth buffer not writable");
e.snake_free(big);
console.log(`wasm_grow=${afterGrow > beforeGrow}`);

e.snake_runtime_finish();
console.log("wasm_finish=ok");

let trapped = false;
try {
  e.wasm_overflow(9223372036854775807n);
} catch (error) {
  trapped = error instanceof WebAssembly.RuntimeError;
}
check(trapped, "overflow did not trap with RuntimeError");
console.log("wasm_overflow=trap");
