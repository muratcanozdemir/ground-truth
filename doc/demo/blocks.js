// Fault lines: measured GPS velocities, and the best rigid turning through a group of them
// (crates/mech/src/block.rs). Velocities are from the Nevada Geodetic Laboratory; see
// doc/map/LICENSE.md.
import { array, context, readouts, redraw, wasm } from "./common.js";

const root = document.querySelector(".blocks-demo");
const version = new URL(import.meta.url).search;
const load = async (name) => (await fetch(new URL(`../map/${name}.json${version}`, import.meta.url))).json();
const [stations, land] = await Promise.all([load("gps"), load("land")]);
const pick = root.querySelector('select[data-name="block"]');
const left = root.querySelector('input[data-name="left"]');
const chart = root.querySelector("canvas");
const GROUPS = [
  ["Central Anatolia", 31, 36, 38, 40],
  ["Western Anatolia and the south Aegean", 23, 30, 34.5, 38.5],
  ["North of the North Anatolian Fault", 28, 40, 41.2, 42.5],
  ["Northern Greece", 19, 24, 39.5, 42],
  ["Anatolia and the Aegean as one piece", 23, 40, 34.5, 40],
];
const [WEST, EAST, SOUTH, NORTH] = [19, 45, 34, 42.5];
for (const [name] of GROUPS) pick.add(new Option(name));
let group, fit;

function solve() {
  const [, w, e, s, n] = GROUPS[pick.selectedIndex];
  group = stations.filter(([, lon, lat]) => lon >= w && lon <= e && lat >= s && lat <= n);
  const flat = group.flatMap(([, , lat, east, north]) => [lat, 0, east, north]);
  group.forEach(([, lon], i) => (flat[4 * i + 1] = lon));
  const address = wasm.input(flat.length);
  new Float64Array(wasm.memory.buffer, address, flat.length).set(flat);
  fit = array(wasm.fit_block(), 4 + 2 * group.length);
}

function arrow(g, x, y, dx, dy, colour) {
  const long = Math.hypot(dx, dy);
  g.strokeStyle = g.fillStyle = colour;
  g.lineWidth = 1.2;
  g.beginPath();
  g.moveTo(x, y);
  g.lineTo(x + dx, y + dy);
  g.stroke();
  if (long < 3) return;
  const turn = Math.atan2(dy, dx);
  g.beginPath();
  g.moveTo(x + dx, y + dy);
  for (const side of [0.45, -0.45]) g.lineTo(x + dx - 5 * Math.cos(turn + side), y + dy - 5 * Math.sin(turn + side));
  g.fill();
}

function draw() {
  const { g, width, height, ink } = context(chart);
  const east = Math.cos((((SOUTH + NORTH) / 2) * Math.PI) / 180);
  const unit = Math.min(width / ((EAST - WEST) * east), height / (NORTH - SOUTH));
  const x = (lon) => (lon - WEST) * east * unit;
  const y = (lat) => (NORTH - lat) * unit;
  g.strokeStyle = ink;
  g.globalAlpha = 0.35;
  g.lineWidth = 1;
  g.beginPath();
  for (const ring of land) {
    ring.forEach(([lon, lat], i) => g[i ? "lineTo" : "moveTo"](x(lon), y(lat)));
    g.closePath();
  }
  g.stroke();
  g.globalAlpha = 1;
  const scale = (unit / 30) * (left.checked ? 4 : 1); // 30 mm a year is a degree
  const inside = new Map(group.map((s, i) => [s[0], i]));
  for (const [code, lon, lat, ve, vn] of stations) {
    const i = inside.get(code);
    if (i === undefined) {
      if (!left.checked) arrow(g, x(lon), y(lat), ve * scale, -vn * scale, "rgba(128, 128, 128, 0.45)");
      continue;
    }
    const [fe, fn] = [fit[4 + 2 * i], fit[5 + 2 * i]];
    if (left.checked) arrow(g, x(lon), y(lat), (ve - fe) * scale, -(vn - fn) * scale, "#f47230");
    else {
      arrow(g, x(lon), y(lat), fe * scale, -fn * scale, "#f47230");
      arrow(g, x(lon), y(lat), ve * scale, -vn * scale, "#257de0");
    }
  }
  g.fillStyle = ink;
  g.fillText(left.checked ? "What the turning leaves over, drawn four times longer" : "Blue: measured. Orange: one rigid turning. Grey: other stations.", 4, 12);
  arrow(g, 12, height - 12, 20 * scale, 0, ink);
  g.fillText(`20 mm a year`, 18 + 20 * scale, height - 8);
}

function update() {
  solve();
  const [misfit, lat, lon, rate] = fit;
  readouts(root.querySelector(".numbers"), [
    ["Stations", String(group.length)],
    ["Left over, typically", `${misfit.toFixed(1)} mm a year`],
    ["Turns about", `${Math.abs(lat).toFixed(0)}°${lat < 0 ? "S" : "N"} ${Math.abs(lon).toFixed(0)}°${lon < 0 ? "W" : "E"}`],
    ["At", `${rate.toFixed(2)}° per million years`],
  ]);
  root.dataset.misfit = misfit;
  root.dataset.stations = group.length;
  draw();
}

pick.onchange = update;
left.onchange = draw;
redraw(root, update);
