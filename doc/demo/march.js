// Fault lines: the North Anatolian earthquakes of 1939 to 1999, one after another, and the stress
// each left on the fault (crates/mech/src/march.rs).
import { MARGIN, array, context, readouts, redraw, wasm } from "./common.js";

const root = document.querySelector(".march-demo");
const knob = Object.fromEntries([...root.querySelectorAll("input[data-name]")].map((i) => [i.dataset.name, i]));
const [chart, profile] = ["ground", "curve"].map((c) => root.querySelector(`canvas.${c}`));
const NAMES = ["1939 Erzincan", "1942 Niksar", "1943 Tosya", "1944 Bolu–Gerede", "1957 Abant", "1967 Mudurnu", "1999 İzmit", "1999 Düzce"];
const FULL = 1; // MPa at full colour
const WARM = [244, 114, 48];
const COOL = [37, 125, 224];
let now;

function solve() {
  const address = wasm.march(Number(knob.count.value), Number(knob.friction.value));
  const [columns, rows, places, next, west, east, south, north, quakes] = array(address, 9);
  // Long enough for the header, the paths, the map and the profile.
  const all = array(address, 9 + 200 + columns * rows + 3 * places);
  let at = 9;
  const path = () => {
    const n = all[at++];
    return Array.from({ length: n }, () => [all[at++], all[at++]]);
  };
  const paths = Array.from({ length: quakes }, () => {
    at++; // the year
    return path();
  });
  const fault = path();
  const grid = all.slice(at, (at += columns * rows));
  const along = Array.from({ length: places }, (_, i) => all.slice(at + 3 * i, at + 3 * i + 3));
  now = { columns, rows, next, west, east, south, north, paths, fault, grid, along };
}

function drawMap() {
  const { g, width, height, ink } = context(chart);
  const { columns, rows, west, east, south, north } = now;
  const x = (lon) => ((lon - west) / (east - west)) * width;
  const y = (lat) => ((north - lat) / (north - south)) * height;
  now.grid.forEach((s, i) => {
    const [r, gr, b] = s > 0 ? WARM : COOL;
    g.fillStyle = `rgba(${r}, ${gr}, ${b}, ${Math.min(Math.abs(s) / FULL, 1) * 0.75})`;
    const col = i % columns;
    const row = Math.floor(i / columns);
    g.fillRect((col * width) / columns, height - ((row + 1) * height) / rows, width / columns + 0.5, height / rows + 0.5);
  });
  const line = (path, wide, colour) => {
    g.strokeStyle = colour;
    g.lineWidth = wide;
    g.beginPath();
    for (const [lon, lat] of path) g.lineTo(x(lon), y(lat));
    g.stroke();
  };
  line(now.fault, 1, ink);
  const count = Number(knob.count.value);
  now.paths.slice(0, count).forEach((p, i) => line(p, i === count - 1 ? 5 : 3, ink));
  g.fillStyle = ink;
  for (const [lon, lat, name, up] of [
    [39.5, 39.75, "Erzincan", 1],
    [36.55, 40.6, "Niksar", -1],
    [33.6, 40.95, "Ilgaz", -1],
    [31.6, 40.72, "Bolu", 1],
    [29.9, 40.76, "İzmit", -1],
    [29.0, 41.02, "İstanbul", 1],
    [41.0, 39.3, "Karlıova", 1],
  ]) {
    g.beginPath();
    g.arc(x(lon), y(lat), 2.5, 0, 7);
    g.fill();
    g.textAlign = lon > 40 ? "right" : "center";
    // A halo in the page's colour keeps names readable over the lines.
    g.strokeStyle = getComputedStyle(document.body).backgroundColor;
    g.lineWidth = 3;
    g.strokeText(name, x(lon), y(lat) + (up > 0 ? -9 : 17));
    g.fillText(name, x(lon), y(lat) + (up > 0 ? -9 : 17));
  }
}

/** The stress along the fault itself, east on the right as on the map. */
function drawAlong() {
  const { g, width, height, ink } = context(profile);
  const long = now.along.at(-1)[0];
  const x = (km) => width - MARGIN - (km / long) * (width - 2 * MARGIN);
  const y = (s) => height / 2 + 6 - (Math.max(-FULL, Math.min(FULL, s)) / FULL) * (height / 2 - 18);
  const wide = (width - 2 * MARGIN) / now.along.length + 0.5;
  for (const [km, s, broken] of now.along) {
    g.fillStyle = broken ? "rgba(128, 128, 128, 0.35)" : s > 0 ? "#f47230" : "#257de0";
    const top = broken ? 16 : Math.min(y(s), y(0));
    g.fillRect(x(km) - wide / 2, top, wide, broken ? height - 20 : Math.abs(y(s) - y(0)));
  }
  g.fillStyle = ink;
  g.fillRect(MARGIN, y(0), width - 2 * MARGIN, 1);
  g.fillText(`Change along the fault (±${FULL} MPa). Grey: already broken. West ← → East`, MARGIN, 12);
}

function draw() {
  drawMap();
  drawAlong();
}

function update() {
  solve();
  const count = Number(knob.count.value);
  readouts(root.querySelector(".numbers"), [
    ["Latest earthquake", count ? NAMES[count - 1] : "none yet"],
    ["Next to break", NAMES[count] ?? "?"],
    ["Stress already added there", Number.isNaN(now.next) ? "–" : `${now.next.toFixed(2)} MPa`],
  ]);
  knob.count.nextElementSibling.value = `${count} of ${NAMES.length}`;
  knob.friction.nextElementSibling.value = Number(knob.friction.value).toFixed(2);
  root.dataset.next = now.next;
  draw();
}

for (const i of Object.values(knob)) i.oninput = update;
solve();
redraw(root, update);
