// The wasm build must give the same answers as the native one.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

const root = new URL("..", import.meta.url);
const bytes = readFileSync(new URL("book/demo/ground_truth.wasm", root));
const wasm = (await WebAssembly.instantiate(bytes)).instance.exports;
const args = ["run", "-q", "--locked", "-p", "mech", "--example", "reference"];
const native = {};
for (const line of execFileSync("cargo", args, { cwd: root, encoding: "utf8", maxBuffer: 1 << 26 }).trim().split("\n")) {
  const [name, value] = line.split(" ");
  (native[name] ??= []).push(Number(value));
}

// Solve first: it may grow the memory, which detaches earlier views of it.
const read = (address, length, skip = 0) => new Float64Array(wasm.memory.buffer, address + 8 * skip, length);
// The inputs of crates/mech/examples/reference.rs.
const cases = {
  beam: () => {
    const at = wasm.beam(70e9, 0.25, 30e3, 6e3, 7e7, 8, 3, 0.4);
    return read(at, native.beam.length, 2);
  },
  site: () => {
    const at = wasm.site(10, 120, 20, 250, 1800, 0.05, 800, 2200, 2.3, 10);
    return read(at, 1);
  },
  field: () => {
    wasm.field_start(0.4, 60, 30, 120, 90);
    const at = wasm.field_step(300);
    return read(at, native.field.length, 1);
  },
  slope: () => read(wasm.slope(10, 0.5, 3e3, 0.35, 20e3, 0.1), native.slope.length),
  stick: () => read(wasm.stick(0.01, 0.015, 1e-5, 5e6, 0.5, 1e-6, 1.25e7, 1600), native.stick.length, 4),
  clay: () => read(wasm.consolidation(0, 0.2), native.clay.length, 121),
  well: () => read(wasm.injection(), native.well.length, 121),
  fold: () => read(wasm.folded(200, 2, 0.12, 7), native.fold.length, 1),
  sand: () => {
    wasm.sand_start(0.4);
    const at = wasm.sand_step(200);
    // x and y of each grain, out of x, y, radius and layer.
    return read(at, 2 * native.sand.length, 2).filter((_, i) => i % 4 < 2);
  },
  mantle: () => {
    wasm.convect_start(1e4);
    const at = wasm.convect_step(100);
    return read(at, native.mantle.length, 4);
  },
  creep: () => read(wasm.creep(8, 1.5, 0.7, 3, 6), native.creep.length),
  ismetpasa: () => read(wasm.creeping_cycle(5e3, 0.01), native.ismetpasa.length, 3),
  march: () => {
    // Skip the header: eight counts and bounds, the paths, then the map.
    const at = wasm.march(4, 0.4);
    const head = read(at, 9);
    let start = 9;
    for (let q = 0; q < head[8]; q++) start += 2 + 2 * read(at, 2, start)[1];
    start += 1 + 2 * read(at, 1, start)[0] + head[0] * head[1];
    return read(at, native.march.length, start);
  },
  dynamic: () => read(wasm.dynamic_rupture(1, 3), native.dynamic.length, 3),
  dip: () => read(wasm.dip_surface(3, 20, 30, 2, 0.5, 50), 482),
  block: () => {
    const stations = [36, 28, -15, -20, 39, 33, -20, 2, 40, 30, -18, -3];
    const at = wasm.input(stations.length);
    new Float64Array(wasm.memory.buffer, at, stations.length).set(stations);
    return read(wasm.fit_block(), 4);
  },
  trigger: () => {
    const all = read(wasm.pressure_front(5, 0.3, 1e8, 0.5, 8000), 102);
    return [all[0], all[101]];
  },
  budget: () => read(wasm.owed(100, 15, 20, 150, 0.8), 3),
  tsunami: () => {
    const at = wasm.tsunami(500, 15e3, 1, 10e3, 1500);
    const [, places] = read(at, 2);
    return read(at, native.tsunami.length, 3 + places);
  },
};
assert.deepEqual(Object.keys(native), Object.keys(cases), "a solver is missing a case");
for (const [name, run] of Object.entries(cases)) {
  const got = run();
  const worst = Math.max(...native[name].map((x, i) => Math.abs(x - got[i]) / Math.max(1, Math.abs(x))));
  // Thousands of adaptive steps carry the last-digit differences of two maths libraries along.
  const allowed = name === "ismetpasa" ? 1e-6 : 1e-9;
  assert(worst < allowed, `${name}: wasm differs from native by ${worst}`);
  const began = performance.now();
  for (let i = 0; i < 5; i++) run();
  console.log(`${name}: wasm matches native (worst ${worst}), ${((performance.now() - began) / 5).toFixed(2)} ms.`);
}
