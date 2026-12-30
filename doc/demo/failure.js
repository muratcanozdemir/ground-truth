// Chapter 3: Mohr–Coulomb failure, and slopes.
import { MARGIN, array, context, format, readouts, redraw, scaleBar, wasm } from "./common.js";

const RAD = Math.PI / 180;

// ---- Squeeze and stretch ----

const depths = {
  wall: { depth: 3, vertical: 18e3 * 3, cohesion: 5e3, friction: 32 },
  // Ten kilometres down, with water pressure carrying its own column.
  crust: { depth: 10e3, vertical: (2700 - 1000) * 9.81 * 10e3, cohesion: 20e6, friction: 35 },
};
const push = document.querySelector(".push-demo");
const squeeze = push.querySelector('input[data-name="squeeze"]');
const mohr = push.querySelector("canvas.mohr");
const block = push.querySelector("canvas.block");
let scene = "wall";

function state() {
  const s = depths[scene];
  const [active, passive, activeDip, passiveDip] = array(wasm.rankine(s.cohesion, s.friction * RAD, s.vertical), 4);
  const t = Number(squeeze.value);
  const horizontal = s.vertical + Math.abs(t) * ((t > 0 ? passive : active) - s.vertical);
  return { ...s, active, passive, horizontal, t, failed: Math.abs(t) >= 1, dip: t > 0 ? passiveDip : activeDip };
}

function drawMohr(s) {
  const { g, width, height, ink } = context(mohr);
  const limit = s.passive * 1.05;
  const tan = Math.tan(s.friction * RAD);
  // The page may draw before the canvas has its size: never a negative scale.
  const unit = Math.max(0, Math.min((width - 2 * MARGIN) / limit, (height - 30) / (s.cohesion + limit * 0.45)));
  const x = (stress) => MARGIN + stress * unit;
  const y = (shear) => height - 20 - shear * unit;
  g.beginPath();
  g.moveTo(MARGIN, y(0));
  g.lineTo(width - MARGIN, y(0));
  g.moveTo(MARGIN, y(0));
  g.lineTo(MARGIN, 4);
  g.stroke();
  g.strokeStyle = "#d1495b";
  g.lineWidth = 2;
  g.beginPath();
  g.moveTo(x(0), y(s.cohesion));
  g.lineTo(x(limit), y(s.cohesion + limit * tan));
  g.stroke();
  const centre = (s.vertical + s.horizontal) / 2;
  const radius = Math.abs(s.vertical - s.horizontal) / 2;
  g.strokeStyle = s.failed ? "#d1495b" : "#3b82c4";
  g.beginPath();
  g.arc(x(centre), y(0), radius * unit, Math.PI, 2 * Math.PI);
  g.stroke();
  if (s.failed) {
    g.beginPath();
    g.arc(x(centre - radius * Math.sin(s.friction * RAD)), y(radius * Math.cos(s.friction * RAD)), 5, 0, 2 * Math.PI);
    g.fill();
  }
  g.fillStyle = ink;
  g.fillText("shear stress τ against normal stress σ", MARGIN + 6, 12);
  g.fillText("σv", x(s.vertical) - 6, height - 6);
  g.fillText("σh", x(s.horizontal) - 6, height - 6);
}

function drawBlock(s) {
  const { g, width, height, ink } = context(block);
  const top = 30;
  const tall = height - top - 30;
  // The block grows or shrinks sideways, greatly exaggerated.
  const wide = Math.min(width - 2 * MARGIN - 60, 2.4 * tall) * (1 - 0.08 * s.t);
  const left = (width - wide) / 2;
  g.fillStyle = scene === "wall" ? "#c9a45c66" : "#d5622b55";
  const slope = Math.tan(s.dip);
  const run = Math.min(wide * 0.9, tall / slope);
  const start = left + wide - run;
  // Once it fails, the two sides slip along the plane. The one on the right lies beneath it: it
  // moves up, relative to the left, if stretched (a normal fault) and down if squeezed (a thrust).
  const slide = s.failed ? (s.t > 0 ? -26 : 26) : 0;
  g.beginPath();
  g.moveTo(left, top);
  g.lineTo(s.failed ? start + run : left + wide, top);
  g.lineTo(s.failed ? start : left + wide, top + tall);
  g.lineTo(left, top + tall);
  g.fill();
  if (s.failed) {
    const dx = slide * Math.cos(s.dip);
    const dy = -slide * Math.sin(s.dip);
    g.beginPath();
    g.moveTo(start + dx, top + tall + dy);
    g.lineTo(start + run + dx, top + dy);
    g.lineTo(left + wide + dx, top + dy);
    g.lineTo(left + wide + dx, top + tall + dy);
    g.fill();
    g.fill(); // twice over: darker than the other side
    g.strokeStyle = "#d1495b";
    g.lineWidth = 3;
    g.beginPath();
    g.moveTo(start, top + tall);
    g.lineTo(start + run, top);
    g.stroke();
  }
  // Arrows for the sideways stress.
  g.strokeStyle = g.fillStyle = ink;
  g.lineWidth = 3;
  for (const side of [-1, 1]) {
    const edge = width / 2 + side * (wide / 2 + 16);
    const length = 8 + 30 * Math.min(1, s.horizontal / s.passive);
    g.beginPath();
    g.moveTo(edge + side * length, top + tall / 2);
    g.lineTo(edge, top + tall / 2);
    g.moveTo(edge + side * 7, top + tall / 2 - 6);
    g.lineTo(edge, top + tall / 2);
    g.lineTo(edge + side * 7, top + tall / 2 + 6);
    g.stroke();
  }
  const name = s.t > 0 ? (scene === "wall" ? "passive failure" : "thrust (reverse) fault") : scene === "wall" ? "active failure" : "normal fault";
  g.fillText(s.failed ? `${name}, dipping ${(s.dip / RAD).toFixed(0)}°` : "standing", MARGIN, 14);
  g.fillText(`${format(s.depth, "m")} ${scene === "wall" ? "behind a wall" : "down in the crust"}`, MARGIN, height - 8);
}

function updatePush() {
  const s = state();
  readouts(push.querySelector(".numbers"), [
    ["Vertical stress σv", format(s.vertical, "Pa")],
    ["Horizontal stress σh", format(s.horizontal, "Pa")],
    ["Gives way when stretched to", format(s.active, "Pa")],
    ["Gives way when squeezed to", format(s.passive, "Pa")],
  ]);
  squeeze.nextElementSibling.value = s.failed ? "failed" : s.t > 0 ? "squeezed" : s.t < 0 ? "stretched" : "at rest";
  push.dataset.ratio = s.horizontal / s.vertical;
  push.dataset.dip = s.dip / RAD;
  drawMohr(s);
  drawBlock(s);
}

for (const button of push.querySelectorAll("button[data-scene]")) {
  button.onclick = () => {
    scene = button.dataset.scene;
    for (const b of push.querySelectorAll("button[data-scene]")) b.setAttribute("aria-pressed", b === button);
    updatePush();
  };
}
squeeze.oninput = updatePush;
redraw(push, updatePush);

// ---- A slope ----

const slopes = document.querySelector(".slope-demo");
const knob = Object.fromEntries([...slopes.querySelectorAll("input[data-name]")].map((i) => [i.dataset.name, i]));
const view = slopes.querySelector("canvas.slope");
const presets = {
  cutting: { height: 1, angle: 26.6, cohesion: Math.log10(3e3), friction: 19.6, water: 0 },
  mountain: { height: 3, angle: 35, cohesion: 6, friction: 35, water: 0 },
};
let solved = { key: "", out: null };

function values() {
  return {
    height: 10 ** Number(knob.height.value),
    angle: Number(knob.angle.value),
    // All the way down is none at all, which a logarithmic slider cannot otherwise reach.
    cohesion: knob.cohesion.value === knob.cohesion.min ? 0 : 10 ** Number(knob.cohesion.value),
    friction: Number(knob.friction.value),
    water: Number(knob.water.value),
  };
}

function updateSlope() {
  const v = values();
  const weight = v.height > 100 ? 26e3 : 20e3;
  // The search takes a moment: only repeat it when something changed.
  const key = JSON.stringify(v);
  if (solved.key !== key) {
    const out = [...array(wasm.slope(v.height, v.angle * RAD, v.cohesion, v.friction * RAD, weight, v.water), 6)];
    solved = { key, out };
  }
  const [safety, cx, cy, radius, from, to] = solved.out;
  const H = v.height;
  const face = H / Math.tan(v.angle * RAD);
  const ground = (x) => Math.max(0, Math.min(H, x * Math.tan(v.angle * RAD)));

  const { g, width, height, ink } = context(view);
  const left = Math.min(-0.8 * H, from - 0.2 * H);
  const right = Math.max(face + 1.2 * H, to + 0.2 * H);
  const unit = Math.min((width - 2 * MARGIN) / (right - left), (height - 40) / (2.1 * H));
  const x = (m) => width / 2 + (m - (left + right) / 2) * unit;
  const y = (m) => height - 24 - (m + 0.8 * H) * unit;
  const fill = H > 100 ? "#d5622b55" : "#c9a45c88";
  const soil = () => {
    g.beginPath();
    g.moveTo(MARGIN, height - 4);
    g.lineTo(MARGIN, y(0));
    g.lineTo(x(0), y(0));
    g.lineTo(x(face), y(H));
    g.lineTo(width - MARGIN, y(H));
    g.lineTo(width - MARGIN, height - 4);
    g.closePath();
  };
  // The sliding mass: ground above, circle below.
  const mass = () => {
    g.beginPath();
    for (let i = 0; i <= 80; i++) {
      const m = from + ((to - from) * i) / 80;
      g.lineTo(x(m), y(ground(m)));
    }
    for (let i = 80; i >= 0; i--) {
      const m = from + ((to - from) * i) / 80;
      g.lineTo(x(m), y(cy - Math.sqrt(Math.max(0, radius ** 2 - (m - cx) ** 2))));
    }
    g.closePath();
  };
  g.fillStyle = fill;
  soil();
  if (safety > 0 && safety < 1) {
    // Cut the mass out, and draw it having turned a little about the circle's centre.
    g.save();
    g.clip();
    g.beginPath();
    g.rect(0, 0, width, height);
    for (let i = 0; i <= 80; i++) {
      const m = from + ((to - from) * i) / 80;
      g.lineTo(x(m), y(ground(m)) - 1);
    }
    for (let i = 80; i >= 0; i--) {
      const m = from + ((to - from) * i) / 80;
      g.lineTo(x(m), y(cy - Math.sqrt(Math.max(0, radius ** 2 - (m - cx) ** 2))));
    }
    g.fill("evenodd");
    g.restore();
    g.save();
    g.translate(x(cx), y(cy));
    g.rotate(-Math.max(0.02, Math.min(0.08, (1 - safety) * 0.4)));
    g.translate(-x(cx), -y(cy));
    mass();
    g.fill();
    g.fillStyle = "#d1495b55";
    g.fill();
    g.restore();
  } else {
    g.fill();
  }
  if (safety > 0) {
    g.strokeStyle = safety < 1 ? "#d1495b" : "#3b82c4";
    g.lineWidth = 3;
    g.beginPath();
    for (let i = 0; i <= 80; i++) {
      const m = from + ((to - from) * i) / 80;
      g.lineTo(x(m), y(cy - Math.sqrt(Math.max(0, radius ** 2 - (m - cx) ** 2))));
    }
    g.stroke();
  }
  scaleBar({ g, height, ink }, (width - 2 * MARGIN) / unit, unit);
  g.fillStyle = ink;
  g.textAlign = "right";
  g.fillText(safety === 0 ? "no slip circle found" : safety < 1 ? "slides" : "stands", width - MARGIN, 14);

  readouts(slopes.querySelector(".numbers"), [
    ["Factor of safety", safety ? safety.toFixed(2) : "–"],
    ["Cohesion over weight, c/γH", (v.cohesion / (weight * H)).toPrecision(2)],
    ["Height", format(H, "m")],
  ]);
  knob.height.nextElementSibling.value = format(H, "m");
  knob.angle.nextElementSibling.value = `${v.angle}°`;
  knob.cohesion.nextElementSibling.value = format(v.cohesion, "Pa");
  knob.friction.nextElementSibling.value = `${v.friction}°`;
  knob.water.nextElementSibling.value = v.water.toFixed(2);
  slopes.dataset.safety = safety;
}

for (const button of slopes.querySelectorAll("button[data-preset]")) {
  button.onclick = () => {
    for (const [name, value] of Object.entries(presets[button.dataset.preset])) knob[name].value = value;
    updateSlope();
  };
}
for (const i of Object.values(knob)) i.oninput = updateSlope;
redraw(slopes, updateSlope);
