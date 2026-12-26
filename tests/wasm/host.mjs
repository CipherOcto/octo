// Node host for the freestanding wasm32 snake module (D029).
// Instantiates with zero imports and exercises the C ABI from JS:
// - Int <-> i64 (JS BigInt), Bool <-> i32 (JS number)
// - Str params are CStr byval flattened to (ptr i32, len i64)
// - Str returns use a caller-provided 16-byte CStr out buffer (sret):
//   pointer at offset 0 (i32), length at offset 8 (i64, little-endian)
// - returned Str buffers are caller-owned and freed with snake_free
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

function readCList(out) {
  const view = new DataView(e.memory.buffer);
  return {
    ptr: view.getInt32(out, true),
    len: Number(view.getBigInt64(out + 8, true)),
  };
}

function allocInts(values) {
  const ptr = e.snake_alloc(BigInt(values.length * 8));
  const view = new DataView(e.memory.buffer);
  values.forEach((value, index) => view.setBigInt64(ptr + index * 8, BigInt(value), true));
  return { ptr, len: values.length };
}

function allocBools(values) {
  const ptr = e.snake_alloc(BigInt(values.length || 1));
  const bytes = new Uint8Array(e.memory.buffer, ptr, values.length);
  values.forEach((value, index) => {
    bytes[index] = value ? 1 : 0;
  });
  return { ptr, len: values.length };
}

function allocStrList(values) {
  const ptr = e.snake_alloc(BigInt(values.length * 16));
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

function readCOptionList(out) {
  const view = new DataView(e.memory.buffer);
  return {
    tag: Number(view.getBigInt64(out, true)),
    ptr: view.getInt32(out + 8, true),
    len: Number(view.getBigInt64(out + 16, true)),
  };
}

function freeStrList(list) {
  for (const entry of list.entries) {
    e.snake_free(entry.ptr);
  }
  e.snake_free(list.ptr);
}

function allocNestedInts(rows) {
  const ptr = e.snake_alloc(BigInt(rows.length * 16));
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
    e.snake_free(row.ptr);
  }
  e.snake_free(list.ptr);
}

function allocNestedStrs(rows) {
  const ptr = e.snake_alloc(BigInt(rows.length * 16));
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
      e.snake_free(entry.ptr);
    }
    e.snake_free(row.ptr);
  }
  e.snake_free(list.ptr);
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

// C ABI scalar lists (D036): ownership transfers into the caller/callee.
// The input buffers allocated below are freed by the snake export's drop;
// returned buffers and sret out slots are freed here with snake_free.
const ints = allocInts([20, 22]);
const sum = e.wasm_sum(ints.ptr, BigInt(ints.len));
check(sum === 42n, `list sum ${sum}`);
console.log(`wasm_sum=${sum}`);

const twiceOut = e.snake_alloc(16n);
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
e.snake_free(twice.ptr);
e.snake_free(twiceOut);

const flags = allocBools([true, false, true]);
const trueCount = e.wasm_count_true(flags.ptr, BigInt(flags.len));
check(trueCount === 2n, `true count ${trueCount}`);
console.log(`wasm_count_true=${trueCount}`);

const invertOut = e.snake_alloc(16n);
const invertInput = allocBools([true, false]);
e.wasm_invert(invertOut, invertInput.ptr, BigInt(invertInput.len));
const inverted = readCList(invertOut);
const invertedBytes = Array.from(new Uint8Array(e.memory.buffer, inverted.ptr, inverted.len));
check(inverted.len === 2 && invertedBytes[0] === 0 && invertedBytes[1] === 1, `invert ${invertedBytes}`);
console.log(`wasm_invert=${invertedBytes.join(",")}`);
e.snake_free(inverted.ptr);
e.snake_free(invertOut);

const joinOut = e.snake_alloc(16n);
const joinInput = allocStrList(["red", "green", "blue"]);
e.wasm_join_strs(joinOut, joinInput.ptr, BigInt(joinInput.len));
const joined = readCStr(joinOut);
check(joined.text === "red|green|blue", `str join ${joined.text}`);
console.log(`wasm_join_strs=${joined.text}`);
e.snake_free(joined.ptr);
e.snake_free(joinOut);

const emptyJoinOut = e.snake_alloc(16n);
const emptyJoinInput = allocStrList([]);
e.wasm_join_strs(emptyJoinOut, emptyJoinInput.ptr, BigInt(emptyJoinInput.len));
const emptyJoined = readCStr(emptyJoinOut);
check(emptyJoined.text === "", `empty str join ${emptyJoined.text}`);
console.log(`wasm_join_empty=${emptyJoined.text === ""}`);
e.snake_free(emptyJoined.ptr);
e.snake_free(emptyJoinOut);

const echoOut = e.snake_alloc(16n);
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
e.snake_free(echoOut);

const makeOut = e.snake_alloc(16n);
const makeInput = allocString("x");
e.wasm_make_strs(makeOut, makeInput.ptr, BigInt(makeInput.len));
const made = readStrList(makeOut);
check(
  made.len === 2 && made.entries[0].text === "lit" && made.entries[1].text === "x!",
  `make strs ${made.entries.map((entry) => entry.text)}`,
);
console.log(`wasm_make_strs=${made.entries.map((entry) => entry.text).join(",")}`);
freeStrList(made);
e.snake_free(makeOut);
e.snake_free(makeInput.ptr);

const nestedInput = allocNestedInts([[1, 2], [], [3, 4, 5]]);
const nestedSum = e.wasm_nested_sum(nestedInput.ptr, BigInt(nestedInput.len));
check(nestedSum === 15n, `nested sum ${nestedSum}`);
console.log(`wasm_nested_sum=${nestedSum}`);

const emptyNested = allocNestedInts([]);
const emptySum = e.wasm_nested_sum(emptyNested.ptr, BigInt(emptyNested.len));
check(emptySum === 0n, `empty nested sum ${emptySum}`);
console.log(`wasm_nested_sum_empty=${emptySum}`);

const nestedMakeOut = e.snake_alloc(16n);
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
e.snake_free(nestedMakeOut);

const nestedStrOut = e.snake_alloc(16n);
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
e.snake_free(nestedStrOut);

const nestedJoinOut = e.snake_alloc(16n);
const nestedJoinInput = allocNestedStrs([["x", "y"], ["z"]]);
e.wasm_nested_str_join(nestedJoinOut, nestedJoinInput.ptr, BigInt(nestedJoinInput.len));
const nestedJoined = readCStr(nestedJoinOut);
check(nestedJoined.text === "xyz", `nested str join ${nestedJoined.text}`);
console.log(`wasm_nested_str_join=${nestedJoined.text}`);
e.snake_free(nestedJoined.ptr);
e.snake_free(nestedJoinOut);

const optIncOut = e.snake_alloc(16n);
e.wasm_opt_inc(optIncOut, 0n, 41n);
const optInc = readCOption(optIncOut);
check(optInc.tag === 0 && optInc.payload === 42, `opt inc ${optInc.tag}/${optInc.payload}`);
console.log(`wasm_opt_inc=${optInc.payload}`);
e.snake_free(optIncOut);

const optNoneOut = e.snake_alloc(16n);
e.wasm_opt_inc(optNoneOut, 1n, 0n);
const optNone = readCOption(optNoneOut);
check(optNone.tag === 1 && optNone.payload === 0, `opt none ${optNone.tag}/${optNone.payload}`);
console.log(`wasm_opt_none=${optNone.tag === 1}`);
e.snake_free(optNoneOut);

const optNotOut = e.snake_alloc(16n);
e.wasm_opt_not(optNotOut, 0n, 1n);
const optNot = readCOption(optNotOut);
check(optNot.tag === 0 && optNot.payload === 0, `opt not ${optNot.tag}/${optNot.payload}`);
console.log(`wasm_opt_not=${optNot.payload !== 0}`);
e.snake_free(optNotOut);

const optNotNoneOut = e.snake_alloc(16n);
e.wasm_opt_not(optNotNoneOut, 1n, 0n);
const optNotNone = readCOption(optNotNoneOut);
check(optNotNone.tag === 1, `opt not none ${optNotNone.tag}`);
console.log(`wasm_opt_not_none=${optNotNone.tag === 1}`);
e.snake_free(optNotNoneOut);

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

const optStrWrapOut = e.snake_alloc(24n);
const optStrWrapInput = allocString("abc");
e.wasm_opt_str_wrap(optStrWrapOut, 0n, optStrWrapInput.ptr, BigInt(optStrWrapInput.len));
const optStrWrapped = readCOptionStr(optStrWrapOut);
check(
  optStrWrapped.tag === 0 && optStrWrapped.text === "[abc]",
  `opt str wrap ${optStrWrapped.tag}/${optStrWrapped.text}`,
);
console.log(`wasm_opt_str_wrap=${optStrWrapped.text}`);
e.snake_free(optStrWrapped.ptr);
e.snake_free(optStrWrapOut);

const optStrNoneOut = e.snake_alloc(24n);
e.wasm_opt_str_wrap(optStrNoneOut, 1n, 0, 0n);
const optStrNone = readCOptionStr(optStrNoneOut);
check(
  optStrNone.tag === 1 && optStrNone.ptr === 0 && optStrNone.len === 0,
  `opt str none ${optStrNone.tag}/${optStrNone.ptr}/${optStrNone.len}`,
);
console.log(`wasm_opt_str_wrap_none=${optStrNone.tag === 1}`);
e.snake_free(optStrNoneOut);

const optStrLitOut = e.snake_alloc(24n);
e.wasm_opt_str_lit(optStrLitOut);
const optStrLit = readCOptionStr(optStrLitOut);
check(
  optStrLit.tag === 0 && optStrLit.text === "literal",
  `opt str lit ${optStrLit.tag}/${optStrLit.text}`,
);
console.log(`wasm_opt_str_lit=${optStrLit.text}`);
e.snake_free(optStrLit.ptr);
e.snake_free(optStrLitOut);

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

const optListMakeOut = e.snake_alloc(24n);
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
e.snake_free(optListMade.ptr);
e.snake_free(optListMakeOut);

const optListNoneOut = e.snake_alloc(24n);
e.wasm_opt_list_none(optListNoneOut);
const optListNone = readCOptionList(optListNoneOut);
check(
  optListNone.tag === 1 && optListNone.ptr === 0 && optListNone.len === 0,
  `opt list none ${optListNone.tag}/${optListNone.ptr}/${optListNone.len}`,
);
console.log(`wasm_opt_list_none=${optListNone.tag === 1}`);
e.snake_free(optListNoneOut);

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

const resIncOut = e.snake_alloc(16n);
e.wasm_result_inc(resIncOut, 0n, 41n);
const resInc = readCOption(resIncOut);
check(resInc.tag === 0 && resInc.payload === 42, `result inc ${resInc.tag}/${resInc.payload}`);
console.log(`wasm_result_inc=${resInc.payload}`);
e.snake_free(resIncOut);

const resIncErrOut = e.snake_alloc(16n);
e.wasm_result_inc(resIncErrOut, 1n, 7n);
const resIncErr = readCOption(resIncErrOut);
check(
  resIncErr.tag === 1 && resIncErr.payload === 7,
  `result inc err ${resIncErr.tag}/${resIncErr.payload}`,
);
console.log(`wasm_result_inc_err=${resIncErr.tag === 1 && resIncErr.payload === 7}`);
e.snake_free(resIncErrOut);

const resMixedOkOut = e.snake_alloc(16n);
e.wasm_result_mixed(resMixedOkOut, 0n, 21n);
const resMixedOk = readCOption(resMixedOkOut);
check(
  resMixedOk.tag === 0 && resMixedOk.payload === 42,
  `result mixed ok ${resMixedOk.tag}/${resMixedOk.payload}`,
);
console.log(`wasm_result_mixed_ok=${resMixedOk.payload}`);
e.snake_free(resMixedOkOut);

const resMixedErrOut = e.snake_alloc(16n);
e.wasm_result_mixed(resMixedErrOut, 1n, 1n);
const resMixedErr = readCOption(resMixedErrOut);
check(
  resMixedErr.tag === 1 && resMixedErr.payload === 0,
  `result mixed err ${resMixedErr.tag}/${resMixedErr.payload}`,
);
console.log(`wasm_result_mixed_err=${resMixedErr.tag === 1 && resMixedErr.payload === 0}`);
e.snake_free(resMixedErrOut);

const resBoolOkOut = e.snake_alloc(16n);
e.wasm_result_bool(resBoolOkOut, 0n, 1n);
const resBoolOk = readCOption(resBoolOkOut);
check(
  resBoolOk.tag === 0 && resBoolOk.payload === 0,
  `result bool ok ${resBoolOk.tag}/${resBoolOk.payload}`,
);
console.log(`wasm_result_bool_ok=${resBoolOk.tag === 0 && resBoolOk.payload === 0}`);
e.snake_free(resBoolOkOut);

const resBoolErrOut = e.snake_alloc(16n);
e.wasm_result_bool(resBoolErrOut, 1n, 1n);
const resBoolErr = readCOption(resBoolErrOut);
check(
  resBoolErr.tag === 1 && resBoolErr.payload === 1,
  `result bool err ${resBoolErr.tag}/${resBoolErr.payload}`,
);
console.log(`wasm_result_bool_err=${resBoolErr.tag === 1 && resBoolErr.payload === 1}`);
e.snake_free(resBoolErrOut);

const resStrHello = allocString("hello");
const resStrLenOk = e.wasm_resstr_len(0n, resStrHello.ptr, BigInt(resStrHello.len));
check(resStrLenOk === 5n, `resstr len ok ${resStrLenOk}`);
console.log(`wasm_resstr_len_ok=${resStrLenOk}`);

const resStrBad = allocString("bad");
const resStrLenErr = e.wasm_resstr_len(1n, resStrBad.ptr, BigInt(resStrBad.len));
check(resStrLenErr === 3n, `resstr len err ${resStrLenErr}`);
console.log(`wasm_resstr_len_err=${resStrLenErr}`);

const resStrWrapOut = e.snake_alloc(24n);
const resStrWrapInput = allocString("abc");
e.wasm_resstr_wrap(resStrWrapOut, 0n, resStrWrapInput.ptr, BigInt(resStrWrapInput.len));
const resStrWrappedOk = readCResultStr(resStrWrapOut);
check(
  resStrWrappedOk.tag === 0 && resStrWrappedOk.text === "<abc>",
  `resstr wrap ok ${resStrWrappedOk.tag}/${resStrWrappedOk.text}`,
);
console.log(`wasm_resstr_wrap_ok=${resStrWrappedOk.text}`);
e.snake_free(resStrWrappedOk.ptr);
e.snake_free(resStrWrapOut);

const resStrWrapErrOut = e.snake_alloc(24n);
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
e.snake_free(resStrWrappedErr.ptr);
e.snake_free(resStrWrapErrOut);

const resStrWrapEmptyOut = e.snake_alloc(24n);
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
e.snake_free(resStrWrappedEmpty.ptr);
e.snake_free(resStrWrapEmptyOut);

const resStrFlipOkOut = e.snake_alloc(24n);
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
e.snake_free(resStrFlippedOk.ptr);
e.snake_free(resStrFlipOkOut);

const resStrFlipErrOut = e.snake_alloc(24n);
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
e.snake_free(resStrFlippedErr.ptr);
e.snake_free(resStrFlipErrOut);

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
