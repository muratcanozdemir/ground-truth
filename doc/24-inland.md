# Gediz, Simav, Sındırgı: faults, fluids or both?

Away from the famous faults, inland western Turkey keeps having earthquakes in clusters. Gediz in
1970 killed over a thousand people, many in the fires that followed. Simav shook in 2011. In 2025
Sındırgı had two shocks of about magnitude 6, eleven weeks apart, among more than a thousand small ones.
This is also a land of **hot springs and geothermal fields**.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/dip.js"></script>
<script type="module" src="demo/pressure.js"></script>

<div class="demo map-demo" data-bounds="27.4,38.4,30.4,39.8" data-since="1970" data-until="1970" data-marks='[[29.4, 39.0, "Gediz", "right"], [28.98, 39.09, "Simav", "above"], [28.17, 39.24, "Sındırgı", "left"], [29.41, 39.42, "Kütahya", "above"]]' aria-label="Inland western Turkey: active faults and earthquakes">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 6 and over, 1970 (Gediz) · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

<figure class="drawing">
<svg viewBox="0 0 620 212" role="img" aria-label="Gediz 1970 and the two Sındırgı earthquakes of 2025">
<path d="M30 120H590" stroke="var(--fg)" fill="none"/>
<path d="M114 120V92" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="114" cy="120" r="12" fill="var(--quake)" fill-opacity="0.75"/>
<text x="114" y="74" text-anchor="middle" font-weight="bold">1970</text>
<text x="114" y="88" text-anchor="middle">Gediz · 7.2</text>
<path d="M523 120V144" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="523" cy="120" r="7" fill="var(--quake)" fill-opacity="0.75"/>
<text x="523" y="148" text-anchor="middle" font-weight="bold">2025</text>
<text x="523" y="162" text-anchor="middle">Sındırgı, Aug · 6.1</text>
<path d="M523 120V58" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="523" cy="120" r="6" fill="var(--quake)" fill-opacity="0.75"/>
<text x="523" y="40" text-anchor="middle" font-weight="bold">2025</text>
<text x="523" y="54" text-anchor="middle">Sındırgı, Oct · 6.0</text>
</svg>
<figcaption>Circle size follows magnitude. A further shock struck Simav in 2011.</figcaption>
</figure>

## Faults

These are normal faults, as in [the grabens](21-grabens.md). Gediz left fissures with a few tens of
centimetres of offset. A cross-section of a fault of that kind:

<div class="demo dip-demo" data-cases='[["A fault like Gediz 1970 (assumed size)", 1, 15, 50, -1.5, 0, 0, 40]]'>
<canvas class="curve" role="img" aria-label="Movement of the surface above the fault"></canvas>
<canvas class="ground" style="height:220px" role="img" aria-label="A cross-section with the fault to scale"></canvas>
<dl class="numbers"></dl>
<p>
<label>Case <select data-name="case"></select></label>
<label>Depth of the upper edge <input type="range" data-name="top" min="0" max="30" step="0.5"> <output></output></label>
<label>Width down the dip <input type="range" data-name="width" min="2" max="150" step="1"> <output></output></label>
<label>Dip <input type="range" data-name="dip" min="5" max="90" step="1"> <output></output></label>
<label>Slip (thrust + / normal −) <input type="range" data-name="slip" min="-30" max="30" step="0.1"> <output></output></label>
<label>Opening <input type="range" data-name="open" min="0" max="5" step="0.1"> <output></output></label>
<label>Second fault at <input type="range" data-name="gap" min="0" max="60" step="1"> <output></output></label>
</p>
</div>

## Fluids

Water under pressure in a fault pushes its two faces apart and lowers the friction holding them,
as in [chapter 5](05-pore-water.md). A rise in pressure does not stay put: it seeps outward, and
faults farther and farther away can come to slip.

<div class="demo pressure-demo">
<canvas class="curve" role="img" aria-label="Pressure rise against distance"></canvas>
<canvas class="ground" role="img" aria-label="Distance reached against time"></canvas>
<dl class="numbers"></dl>
<p>
<label>Pressure rise at the source <input type="range" data-name="source" min="0.5" max="15" step="0.5" value="2"> <output></output></label>
<label>Rise the fault needs <input type="range" data-name="needed" min="0.05" max="3" step="0.05" value="0.2"> <output></output></label>
<label>Years <input type="range" data-name="years" min="1" max="50" step="1" value="1"> <output></output></label>
<label>Ease of flow (log scale) <input type="range" data-name="d" min="-3" max="1" step="0.1" value="-0.3"> <output></output></label>
</p>
</div>

1. **Time.** The reach grows as the square root of time: four times as long to go twice as far.
2. **Ease of flow.** Cracked rock passes pressure quickly; tight rock hardly at all.
3. **What the fault needs.** A fault already close to slipping needs only a small rise.

```rust,ignore
{{#include ../crates/mech/src/trigger.rs:front}}
```

## Faults, fluids, or both?

A swarm that **creeps outward** as the square root of time is a mark of fluids. A main shock with
aftershocks that die away is the mark of a fault loading its neighbours. Sındırgı has a main shock of its own
and lies in geothermal country, which invites both explanations, and **this page cannot decide**: it would need the times and places
of the small shocks, which it has not analysed.

The pressure model is one-dimensional, from a source held at a steady pressure. Real rock flows
unevenly, mostly along cracks.

## Where this comes from

Wikipedia's articles on the 1970 Gediz and 2025 Balıkesir earthquakes (read December 2026).

## Exercises

1. A front is 1 km out after a month. Where is it after four months?
2. Why would a hot spring change after an earthquake?
3. What would you plot from an earthquake catalogue to test for fluids?
