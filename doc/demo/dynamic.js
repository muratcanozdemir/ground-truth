// Fault lines: a rupture with inertia, as place against time (crates/mech/src/dynamic.rs).
import { array, context, readouts, redraw, wasm } from "./common.js";

const root = document.querySelector(".dynamic-demo");
const knob = root.querySelector('input[data-name="excess"]');
const chart = root.querySelector("canvas");
const PLACES = 500; // of 100 m each, as in mech::dynamic
const SECONDS = 7;
const SHEAR = 3400;
const PRESSURE = SHEAR * Math.sqrt(3);
let run;

function solve() {
  const address = wasm.dynamic_rupture(Number(knob.value), SECONDS);
  const [every, rows, speed] = array(address, 3);
  const all = array(address, 3 + PLACES + rows * PLACES);
  run = { every, rows, speed, slip: all.slice(3, 3 + PLACES), rate: all.slice(3 + PLACES) };
}

function draw() {
  const { g, width, height, ink } = context(chart);
  const top = 18;
  const tall = height - top - 18;
  const x = (km) => ((km + 25) / 50) * width;
  const y = (t) => top + (t / SECONDS) * tall;
  run.rate.forEach((v, k) => {
    if (v < 0.05) return;
    const i = k % PLACES;
    const row = Math.floor(k / PLACES);
    g.fillStyle = `rgba(244, 114, 48, ${Math.min(v / 4, 1)})`;
    g.fillRect(x(i * 0.1 - 25), y(row * run.every), width / PLACES + 0.6, (run.every / SECONDS) * tall + 0.6);
  });
  // How far the two waves have got.
  for (const [speed, name, colour] of [[SHEAR, "shear wave", "#257de0"], [PRESSURE, "pressure wave", "#00a888"]]) {
    g.strokeStyle = colour;
    g.lineWidth = 1.5;
    g.setLineDash([5, 4]);
    g.beginPath();
    g.moveTo(x((speed * SECONDS) / 1000), y(SECONDS));
    g.lineTo(x(0), y(0));
    g.lineTo(x((-speed * SECONDS) / 1000), y(SECONDS));
    g.stroke();
    g.setLineDash([]);
    g.fillStyle = colour;
    const t = name === "shear wave" ? 5.6 : 2.6;
    g.textAlign = "left";
    g.fillText(name, x((speed * t) / 1000) + 4, y(t));
  }
  g.fillStyle = ink;
  g.fillText("Along the fault, 50 km. Time runs down, 7 s. Orange: slipping.", 4, 12);
  g.fillText("−25 km", 0, height - 4);
  g.textAlign = "right";
  g.fillText("25 km", width, height - 4);
}

function update() {
  solve();
  const speed = run.speed / 1000;
  readouts(root.querySelector(".numbers"), [
    ["Front speed, 14–18 km out", Number.isNaN(speed) ? "did not get there" : `${speed.toFixed(1)} km/s`],
    ["Against the shear wave", Number.isNaN(speed) ? "–" : speed > SHEAR / 1000 ? "faster: supershear" : "slower"],
    ["Slip in the middle", `${run.slip[PLACES / 2].toFixed(1)} m`],
  ]);
  knob.nextElementSibling.value = Number(knob.value).toFixed(1);
  root.dataset.speed = run.speed;
  draw();
}

knob.onchange = update;
knob.oninput = () => (knob.nextElementSibling.value = Number(knob.value).toFixed(1));
solve();
redraw(root, update);
