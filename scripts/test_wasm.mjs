// The wasm build must give the same answer as the native one.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

const root = new URL("..", import.meta.url);
const bytes = readFileSync(new URL("book/demo/ground_truth.wasm", root));
const wasm = (await WebAssembly.instantiate(bytes)).instance.exports;
const args = ["run", "-q", "--locked", "-p", "mech", "--example", "reference"];
const native = execFileSync("cargo", args, { cwd: root, encoding: "utf8" }).trim().split("\n").map(Number);

// The inputs of crates/mech/examples/reference.rs.
const solve = () => wasm.beam(70e9, 0.25, 30e3, 6e3, 7e7, 8, 3, 0.4);
const at = solve() + 16; // Solve first: it may grow the memory.
const got = new Float64Array(wasm.memory.buffer, at, native.length);
const worst = Math.max(...native.map((x, i) => Math.abs(x - got[i]) / Math.max(1, Math.abs(x))));
assert(worst < 1e-9, `wasm differs from native by ${worst}`);

for (let i = 0; i < 200; i++) solve();
const began = performance.now();
for (let i = 0; i < 1000; i++) solve();
console.log(`wasm matches native (worst ${worst}); ${((performance.now() - began) / 1000).toFixed(3)} ms per solve.`);
