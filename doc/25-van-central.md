# Van and Central Anatolia

Two parts of Turkey lie away from the great faults. In the far east, around Lake Van, Arabia's
push shortens the crust and faults **overthrust**. In the middle, Central Anatolia moves almost as
one piece, and its faults are slow.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/dip.js"></script>
<script type="module" src="demo/budget.js"></script>

<div class="demo map-demo" data-bounds="31.5,37.2,45.0,40.6" data-since="2011" data-until="2011" data-marks='[[43.38, 38.5, "Van", "below"], [43.1, 38.99, "Erciş", "above"], [34.16, 39.15, "Kırşehir", "above"], [33.5, 38.8, "Tuz Gölü", "left"], [32.85, 39.93, "Ankara", "above"]]' aria-label="Central and eastern Turkey: active faults and earthquakes">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 6 and over, 2011 · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

<figure class="drawing">
<svg viewBox="0 0 600 128" role="img" aria-label="Bar chart: deaths in the Van earthquakes of 2011 and the Kırşehir earthquake of 1938">
<text x="180" y="23" text-anchor="end" font-weight="bold">2011 Van</text>
<text x="180" y="38" text-anchor="end">Mw 7.1</text>
<rect x="190" y="16" width="270" height="20" rx="3" fill="var(--quake)"/>
<text x="466" y="31" text-anchor="start">604 dead</text>
<text x="180" y="61" text-anchor="end" font-weight="bold">2011 Van, 9 Nov</text>
<text x="180" y="76" text-anchor="end">Mw 5.6</text>
<rect x="190" y="54" width="17" height="20" rx="3" fill="var(--water)"/>
<text x="213" y="69" text-anchor="start">38 dead</text>
<text x="180" y="99" text-anchor="end" font-weight="bold">1938 Kırşehir</text>
<text x="180" y="114" text-anchor="end">Mw 6.6</text>
<rect x="190" y="92" width="100" height="20" rx="3" fill="var(--quake)"/>
<text x="296" y="107" text-anchor="start">224</text>
</svg>
<figcaption>Reported deaths.</figcaption>
</figure>

## Van, 2011: a fault that stayed buried

The magnitude 7.1 of 23 October 2011 slipped about 2 m on a plane some 60 km by 20 km, dipping about
35°, at 10 to 15 km depth. No clear surface rupture appeared. The ground above still moved:

<div class="demo dip-demo" data-cases='[["Van 2011: a buried thrust", 8, 20, 35, 2, 0, 0, 50]]'>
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

**Raise the upper edge to the surface** and a step appears. Buried, the same slip makes a broad
swell that only instruments and satellites see.

```rust,ignore
{{#include ../crates/mech/src/dip.rs:surface}}
```

## Central Anatolia: slow is not safe

[The GPS fit](23-anatolia.md) finds central Anatolia close to rigid, but not perfectly. Faults such
as the one along the Tuz Gölü (Salt Lake) are
thought to move very slowly, a millimetre a year or so, so that large
earthquakes on them may be thousands of years apart, longer than any written record here. In 1938
a magnitude 6.6 struck near Kırşehir.

The numbers below are **illustrative only**: this page has no measured length, rate or last date for
the Tuz Gölü fault.

<div class="demo budget-demo" data-stretches='[["A slow fault, quiet for 3000 years (hypothetical)", 60, 1, -974]]'>
<canvas class="plot" role="img" aria-label="Slip owed by the fault, growing with the years"></canvas>
<dl class="numbers"></dl>
<p>
<label>Stretch <select data-name="stretch"></select></label>
<label>Length <input type="range" data-name="length" min="10" max="300" step="5"> <output></output></label>
<label>Slip rate <input type="range" data-name="rate" min="1" max="30" step="0.5"> <output></output></label>
<label>Locked down to <input type="range" data-name="depth" min="5" max="25" step="1" value="15"> <output></output></label>
<label>Share stored <input type="range" data-name="locked" min="0.1" max="1" step="0.05" value="1"> <output></output></label>
</p>
</div>

```rust,ignore
{{#include ../crates/mech/src/budget.rs:budget}}
```

A millimetre a year for 3,000 years is 3 m of slip, and that is magnitude 7.

## Where this comes from

Wikipedia's articles on the 2011 Van and 1938 Kırşehir earthquakes (read December 2026).

## Exercises

1. Why does a buried fault make a wider, lower bulge than one that reaches the surface?
2. How would you find the date of an earthquake older than any writing?
3. Why might building rules matter more than fault maps where earthquakes are very rare?
