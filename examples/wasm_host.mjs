// Node host for examples/wasm_library.snake.
//
//   cargo run -q -p snake-cli -- build examples/wasm_library.snake \
//     --library --target wasm32-unknown-unknown -o /tmp/wasm_library.wasm
//   node examples/wasm_host.mjs /tmp/wasm_library.wasm

import fs from "node:fs";

const module = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const instance = await WebAssembly.instantiate(module, {});
const e = instance.exports;
console.log(`add=${e.add(20n, 22n)}`);
console.log(`flip=${e.flip(1)}${e.flip(0)}`);
