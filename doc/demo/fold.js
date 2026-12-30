// Chapter 6: a stiff layer squeezed along its length.
import { MARGIN, array, context, format, readouts, redraw, scaleBar, wasm } from "./common.js";

const YEAR = 3.156e7;
const SPAN = 60;
const root = document.querySelector(".fold-demo");
const knob = Object.fromEntries([...root.querySelectorAll("input[data-name]")].map((i) => [i.dataset.name, i]));
const [layer, plot] = ["layer", "choice"].map((c) => root.querySelector(`canvas.${c}`));
const scenes = {
  // A steel face on a foam core; a quartz vein in weaker rock.
  panel: { thick: 5e-4, sides: 1, ratio: 4.6, strain: 0.0025, most: 0.005, elastic: true },
  rock: { thick: 1, sides: 2, ratio: 2.3, strain: 0.09, most: 0.2, elastic: false },
};
let scene = "panel";
let seed = 1;

function solve() {
  const s = scenes[scene];
  const ratio = 10 ** Number(knob.ratio.value);
  const strain = Number(knob.strain.value) * s.most;
  if (s.elastic) {
    const [wavelength, critical, height] = array(wasm.wrinkled(ratio, s.sides, strain), 3);
    const length = SPAN * Math.exp(-strain) * (wavelength / 25);
    const w = Array.from({ length: 600 }, (_, i) => height * Math.sin((2 * Math.PI * (i / 599) * length) / wavelength));
    return { ...s, ratio, strain, wavelength, critical, height, length, w };
  }
  const out = array(wasm.folded(ratio, s.sides, strain, seed), 601);
  const w = out.slice(1);
  return { ...s, ratio, strain, wavelength: out[0], length: SPAN * Math.exp(-strain), w };
}

function drawLayer(v) {
  const { g, width, height, ink } = context(layer);
  const unit = (width - 2 * MARGIN) / (v.elastic ? v.length : SPAN);
  // A thin steel skin would not be seen: draw thickness and deflection several times over.
  const tall = v.elastic ? Math.max(1, 6 / unit) : 1;
  const middle = height / 2;
  const x = (i) => width / 2 + (i / 599 - 0.5) * v.length * unit;
  const y = (i) => middle + v.w[i] * unit * tall;
  const thick = Math.max(3, unit * tall);
  g.fillStyle = v.elastic ? "#d9c27b55" : "#77777755";
  g.beginPath();
  for (let i = 0; i < 600; i++) g.lineTo(x(i), y(i));
  g.lineTo(x(599), height - 30);
  g.lineTo(x(0), height - 30);
  g.fill();
  if (!v.elastic) {
    g.beginPath();
    for (let i = 0; i < 600; i++) g.lineTo(x(i), y(i));
    g.lineTo(x(599), 20);
    g.lineTo(x(0), 20);
    g.fill();
  }
  g.strokeStyle = v.elastic ? ink : "#d5622b";
  g.lineWidth = thick;
  g.beginPath();
  for (let i = 0; i < 600; i++) g.lineTo(x(i), y(i));
  g.stroke();
  scaleBar({ g, height, ink }, ((width - 2 * MARGIN) / unit) * v.thick, unit / v.thick);
  g.fillStyle = ink;
  g.textAlign = "right";
  g.fillText(tall > 1.05 ? `Thickness and height drawn ×${tall.toFixed(0)}` : "To scale", width - MARGIN, 12);
}

function drawChoice(v) {
  const { g, width, height, ink } = context(plot);
  // Wavelengths from 3 to 300 thicknesses, each step the same factor.
  const at = (t) => 3 * 100 ** t;
  const value = (wavelength) => {
    const k = (2 * Math.PI) / wavelength;
    if (!v.elastic) return wasm.fold_growth(v.ratio, v.sides, k);
    // The squeeze needed to hold a ripple of this wavelength.
    return k ** 2 / 12 + v.sides / (2 * v.ratio * k);
  };
  const values = Array.from({ length: 200 }, (_, i) => value(at(i / 199)));
  const most = v.elastic ? Math.max(4 * v.critical, 1.2 * v.strain) : Math.max(...values);
  const x = (wavelength) => MARGIN + (Math.log(wavelength / 3) / Math.log(100)) * (width - 2 * MARGIN);
  // Values past the top leave the picture: the clip cuts them off.
  const y = (q) => height - 18 - (q / most) * (height - 36);
  g.save();
  g.beginPath();
  g.rect(0, 16, width, height);
  g.clip();
  g.strokeStyle = "#3b82c4";
  g.lineWidth = 2;
  g.beginPath();
  values.forEach((q, i) => g.lineTo(x(at(i / 199)), y(q)));
  g.stroke();
  g.restore();
  g.strokeStyle = ink;
  g.beginPath();
  g.moveTo(x(v.wavelength), 16);
  g.lineTo(x(v.wavelength), height - 18);
  g.stroke();
  if (v.elastic && v.strain > 0) {
    g.setLineDash([4, 4]);
    g.beginPath();
    g.moveTo(MARGIN, y(v.strain));
    g.lineTo(width - MARGIN, y(v.strain));
    g.stroke();
    g.setLineDash([]);
  }
  g.fillText(v.elastic ? "Squeeze needed to hold each wavelength (dashed: the squeeze applied)" : "How fast each wavelength grows", MARGIN, 11);
  for (const n of [3, 10, 30, 100, 300]) g.fillText(format(n * v.thick, "m"), x(n) - (n === 300 ? 40 : n === 3 ? 0 : 14), height - 4);
}

function update() {
  const v = solve();
  drawLayer(v);
  drawChoice(v);
  const steepest = Math.max(...v.w.slice(1).map((w, i) => Math.abs(w - v.w[i]) / (v.length / 599)));
  const numbers = [
    ["Layer thickness", format(v.thick, "m")],
    ["Preferred wavelength", format(v.wavelength * v.thick, "m")],
    ["Squeeze", `${(100 * v.strain).toFixed(v.elastic ? 2 : 1)} %`],
  ];
  if (v.elastic) {
    numbers.push(["Wrinkles begin at", `${(100 * v.critical).toFixed(3)} %`]);
    numbers.push(["Wrinkle height", format(v.height * v.thick, "m")]);
  } else {
    // A geologist's strain rate.
    numbers.push(["Time taken, at 10⁻¹⁴ per second", `${Math.round(v.strain / 1e-14 / YEAR / 1000)} thousand years`]);
  }
  readouts(root.querySelector(".numbers"), numbers);
  root.querySelector(".warning").hidden = steepest < 0.3;
  knob.ratio.previousElementSibling.textContent = v.elastic ? "Stiffness, skin over core" : "Viscosity, layer over surround";
  knob.ratio.nextElementSibling.value = `× ${Math.round(v.ratio).toLocaleString("en")}`;
  knob.strain.nextElementSibling.value = `${(100 * v.strain).toFixed(v.elastic ? 2 : 1)} %`;
  root.querySelector("button.seed").hidden = v.elastic;
  root.dataset.wavelength = v.wavelength * v.thick;
  root.dataset.height = Math.max(...v.w.map(Math.abs));
}

for (const button of root.querySelectorAll("button[data-scene]")) {
  button.onclick = () => {
    scene = button.dataset.scene;
    for (const b of root.querySelectorAll("button[data-scene]")) b.setAttribute("aria-pressed", b === button);
    knob.ratio.value = scenes[scene].ratio;
    knob.strain.value = scenes[scene].strain / scenes[scene].most;
    update();
  };
}
for (const i of Object.values(knob)) i.oninput = update;
root.querySelector("button.seed").onclick = () => {
  seed++;
  update();
};
redraw(root, update);
