# The Japan Trench, 2011

On 11 March 2011 the sea floor off north-eastern Japan moved on a face some 500 km long and
200 km wide. At magnitude 9.0 to 9.1, it is the largest earthquake in this book. About 20,000
people were killed or left missing, most by the water.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/dip.js"></script>

<div class="demo map-demo" data-region="japan" data-bounds="135,32,148,43" data-since="2011" data-until="2011" data-marks='[[142.37, 38.3, "2011", "right"], [140.87, 38.27, "Sendai", "left"], [139.69, 35.69, "Tokyo", "left"], [141.95, 39.64, "Miyako", "above"]]' aria-label="Japan and the Japan Trench: active faults and earthquakes">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 7 and over, those of 2011 · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

<figure class="drawing">
<svg viewBox="0 0 600 128" role="img" aria-label="Bar chart of tsunami heights in 2011: 40.5 m at Miyako, 7.3 m at Sōma and 6.8 m at Kamaishi">
<text x="180" y="23" text-anchor="end" font-weight="bold">Miyako</text>
<text x="180" y="38" text-anchor="end">highest reported</text>
<rect x="190" y="16" width="270" height="20" rx="3" fill="var(--quake)"/>
<text x="466" y="31" text-anchor="start">40.5 m</text>
<text x="180" y="61" text-anchor="end" font-weight="bold">Sōma</text>
<text x="180" y="76" text-anchor="end">observed</text>
<rect x="190" y="54" width="49" height="20" rx="3" fill="var(--water)"/>
<text x="245" y="69" text-anchor="start">7.3 m</text>
<text x="180" y="99" text-anchor="end" font-weight="bold">Kamaishi</text>
<text x="180" y="114" text-anchor="end">observed</text>
<rect x="190" y="92" width="45" height="20" rx="3" fill="var(--water)"/>
<text x="241" y="107" text-anchor="start">6.8 m</text>
</svg>
<figcaption>Reported heights of different kinds: a run-up on land and gauge readings.</figcaption>
</figure>

## A plate contact that gave way

The Pacific plate goes down under Japan at 8 to 9 cm a year, four times the pace of the North
Anatolian Fault. Near the trench the contact is shallow, and in 2011 it slipped there too.

<div class="demo dip-demo" data-cases='[["Tōhoku 2011: the plate contact (assumed geometry)", 2, 150, 12, 30, 0, 0, 300]]'>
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

1. **The sea floor rises** by metres over the upper part of the fault. That lifted water is the
   [tsunami](12-izmir.md).
2. **The coast sinks.** Japan's shore dropped by 0.3 to 1.2 m, which let the water in further.
3. **Cut the width in half** and see which of the two changes more.

```rust,ignore
{{#include ../crates/mech/src/dip.rs:surface}}
```

The geometry and 30 m of slip are assumptions of the right order, on a flat cross-section of a curved
and uneven surface.

## What was missed

The shallow edge of the contact had been widely thought unable to store much strain. Sand layers
from older great waves, found far inland, had already said otherwise: about one every 800 to 1,100
years.

## Where this comes from

Wikipedia's article on the 2011 Tōhoku earthquake and tsunami (read December 2026); several figures
there were read in summary.

## Exercises

1. A long wave in 4,000 m of water moves how fast?
2. Why is a falling coast worse than a still one when a wave comes?
3. Why do sand layers tell of earthquakes that no one wrote down?
