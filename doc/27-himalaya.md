# The Himalaya

India is driving into Asia, and the Himalaya is the wreckage. Under the whole range, for more
than 2,000 km, lies one gently dipping thrust: India sliding beneath at about 10°. It takes up about
20 mm a year, and it is locked for some 100 km down-dip.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/dip.js"></script>
<script type="module" src="demo/budget.js"></script>

<div class="demo map-demo" data-region="himalaya" data-bounds="71,25,97,37" data-since="2015" data-until="2015" data-marks='[[85.32, 27.71, "Kathmandu", "below"], [84.7, 28.23, "2015", "above"], [73.6, 34.4, "Kashmir 2005", "right"], [91.8, 26.2, "Assam", "below"]]' aria-label="The Himalaya: active faults and earthquakes">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 6.5 and over, those of 2015 · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

<figure class="drawing">
<svg viewBox="0 0 620 212" role="img" aria-label="Great Himalayan earthquakes since 1505">
<path d="M30 120H590" stroke="var(--fg)" fill="none"/>
<path d="M63 120V92" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="63" cy="120" r="17" fill="var(--quake)" fill-opacity="0.75"/>
<text x="63" y="74" text-anchor="start" font-weight="bold">1505</text>
<text x="63" y="88" text-anchor="start">Western Nepal · 8.2</text>
<path d="M340 120V144" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="340" cy="120" r="16" fill="var(--quake)" fill-opacity="0.75"/>
<text x="340" y="148" text-anchor="middle" font-weight="bold">1803</text>
<text x="340" y="162" text-anchor="middle">Kumaon · 7.8</text>
<path d="M435 120V58" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="435" cy="120" r="16" fill="var(--quake)" fill-opacity="0.75"/>
<text x="435" y="40" text-anchor="middle" font-weight="bold">1905</text>
<text x="435" y="54" text-anchor="middle">Kangra · 7.9</text>
<path d="M462 120V178" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="462" cy="120" r="17" fill="var(--quake)" fill-opacity="0.75"/>
<text x="462" y="182" text-anchor="middle" font-weight="bold">1934</text>
<text x="462" y="196" text-anchor="middle">Bihar · 8.1</text>
<path d="M476 120V92" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="476" cy="120" r="20" fill="var(--quake)" fill-opacity="0.75"/>
<text x="476" y="74" text-anchor="middle" font-weight="bold">1950</text>
<text x="476" y="88" text-anchor="middle">Assam · 8.6</text>
<path d="M537 120V144" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="537" cy="120" r="16" fill="var(--quake)" fill-opacity="0.75"/>
<text x="537" y="148" text-anchor="end" font-weight="bold">2015</text>
<text x="537" y="162" text-anchor="end">Gorkha · 7.8</text>
</svg>
<figcaption>Some of the great ones along the arc.</figcaption>
</figure>

## A flat thrust

<div class="demo dip-demo" data-cases='[["Gorkha 2015: a slip on the buried thrust", 8, 60, 11, 3, 0, 0, 150], ["A great one reaching the front", 0.5, 120, 10, 8, 0, 0, 200]]'>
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

1. **2015** stopped short of the surface at the mountain front. The ground above rose, and beyond
   it, higher in the range, **sank**.
2. **A great rupture** that runs to the front breaks the surface and moves far more.

```rust,ignore
{{#include ../crates/mech/src/dip.rs:surface}}
```

About 9,000 people died in 2015. The stretch west of it, some 600 km, has not broken since 1505.

## What is owed

<div class="demo budget-demo" data-stretches='[["Western Nepal gap, since 1505", 300, 20, 1505], ["Kashmir gap (date assumed)", 200, 15, 1500]]'>
<canvas class="plot" role="img" aria-label="Slip owed by the fault, growing with the years"></canvas>
<dl class="numbers"></dl>
<p>
<label>Stretch <select data-name="stretch"></select></label>
<label>Length <input type="range" data-name="length" min="10" max="300" step="5"> <output></output></label>
<label>Slip rate <input type="range" data-name="rate" min="1" max="30" step="0.5"> <output></output></label>
<label>Locked down to <input type="range" data-name="depth" min="5" max="25" step="1" value="20"> <output></output></label>
<label>Share stored <input type="range" data-name="locked" min="0.1" max="1" step="0.05" value="1"> <output></output></label>
</p>
</div>

The "depth" here stands for the down-dip width of the locked face, which on so flat a thrust is far
more than its depth: the slider understates it, so read these magnitudes as **too low**.

## Where this comes from

Wikipedia's articles on the April 2015 Nepal earthquake and the Main Himalayan Thrust (read
December 2026).

## Exercises

1. Why does a gently dipping fault make larger earthquakes than a steep one of the same depth?
2. At 20 mm a year, what has built up since 1505?
3. Why did some of the high peaks lose height in 2015?
