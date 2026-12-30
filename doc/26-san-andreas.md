# The San Andreas Fault

California's San Andreas is the most studied fault on Earth: some 1,300 km of right-lateral
boundary between the Pacific and North American plates. It does all three things the Turkish faults
do. Parts creep, parts repeat, and parts are silent.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/budget.js"></script>

<div class="demo map-demo" data-region="california" data-bounds="-125,32.3,-113.5,41.8" data-since="1900" data-until="2100" data-marks='[[-122.42, 37.77, "San Francisco", "left"], [-118.24, 34.05, "Los Angeles", "below"], [-120.43, 35.9, "Parkfield", "right"], [-119.8, 35.2, "Carrizo", "left"]]' aria-label="California: active faults and earthquakes">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 5.5 and over, all since 1900 · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

<figure class="drawing">
<svg viewBox="0 0 600 90" role="img" aria-label="Bar chart of rupture lengths: 350 km in 1857 and 476 km in 1906">
<text x="180" y="23" text-anchor="end" font-weight="bold">1857 Fort Tejon</text>
<text x="180" y="38" text-anchor="end">Mw 7.9</text>
<rect x="190" y="16" width="199" height="20" rx="3" fill="var(--quake)"/>
<text x="395" y="31" text-anchor="start">350 km</text>
<text x="180" y="61" text-anchor="end" font-weight="bold">1906 San Francisco</text>
<text x="180" y="76" text-anchor="end">Mw 7.9</text>
<rect x="190" y="54" width="270" height="20" rx="3" fill="var(--quake)"/>
<text x="466" y="69" text-anchor="start">476 km</text>
</svg>
<figcaption>The two great ruptures of the San Andreas.</figcaption>
</figure>

- **1906** broke the north, with up to 6 m of offset. It gave the idea that rock stores strain and
  springs back.
- **1857** broke the middle, from Parkfield to Wrightwood, on average 4.5 m.
- **Between them** the fault creeps, as at [İsmetpaşa](10-ismetpasa.md).
- **The far south** has not had a great earthquake in the written record.

## What each stretch owes

<div class="demo budget-demo" data-stretches='[["Mojave, since 1857", 150, 28, 1857], ["Carrizo, since 1857", 150, 34, 1857], ["Northern, since 1906", 300, 20, 1906]]'>
<canvas class="plot" role="img" aria-label="Slip owed by the fault, growing with the years"></canvas>
<dl class="numbers"></dl>
<p>
<label>Stretch <select data-name="stretch"></select></label>
<label>Length <input type="range" data-name="length" min="10" max="300" step="5"> <output></output></label>
<label>Slip rate <input type="range" data-name="rate" min="1" max="30" step="0.5"> <output></output></label>
<label>Locked down to <input type="range" data-name="depth" min="5" max="25" step="1" value="12"> <output></output></label>
<label>Share stored <input type="range" data-name="locked" min="0.1" max="1" step="0.05" value="1"> <output></output></label>
</p>
</div>

```rust,ignore
{{#include ../crates/mech/src/budget.rs:budget}}
```

The last large event on the southernmost stretch is not given by this page's sources, so it is left
out rather than guessed.

## Beside Turkey

The San Andreas and [North Anatolian](13-march.md) faults are often compared: both long, straight,
right-lateral. California's slips faster, 34 mm a year against about 20, so it repays its debts
sooner.

## Where this comes from

Wikipedia's articles on the San Andreas Fault and the 1857 and 1906 earthquakes (read December
2026). Stretch lengths are round assumptions.

## Exercises

1. At 34 mm a year, how long does the Carrizo stretch take to owe the 4.5 m it slipped in 1857?
2. Why can a creeping middle section stop a rupture?
3. Which stretch would the budget rank first, and what does the budget leave out?
