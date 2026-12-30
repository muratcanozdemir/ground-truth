# The Gediz and Menderes valleys

Western Turkey is being **pulled apart**, north to south. Where crust stretches it breaks along
normal faults, and the strips between them sink. The long flat valleys of the Gediz and the Büyük
Menderes rivers are those sunken strips: **grabens**. The farms are there because the faults are.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/dip.js"></script>

<div class="demo map-demo" data-bounds="26.6,37.2,29.8,39.1" data-since="1900" data-until="2100" data-marks='[[28.4, 38.5, "Gediz valley", "above"], [28.2, 37.85, "Büyük Menderes", "below"], [27.14, 38.42, "İzmir", "left"], [29.09, 37.77, "Denizli", "right"], [27.85, 37.85, "Aydın", "below"]]' aria-label="Western Anatolia: the Gediz and Menderes valleys, faults and earthquakes">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 6 and over, all since 1900 · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

## Why they dip like that

[Chapter 3](03-failure.md) gives the angle at which rock breaks when the weight above is the largest
squeeze: faults dip steeply, about 60°. The side above the fault slides down.

## Make a valley

<div class="demo dip-demo" data-cases='[["Two faults facing each other (a graben)", 0.5, 15, 50, -2, 0, 20, 50], ["One fault (a half graben)", 0.5, 15, 50, -2, 0, 0, 50], ["A low-angle fault", 0.5, 25, 25, -2, 0, 0, 60]]'>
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

1. **One fault**: the hanging side drops and tilts, the other side rises a little. Much of western
   Anatolia's valleys are lopsided like this.
2. **Two facing faults**: the floor between drops as a block, with shoulders either side.
3. **One earthquake is a metre or two.** A valley is this repeated for millions of years, partly
   refilled by river mud, which is why it is flat.

```rust,ignore
{{#include ../crates/mech/src/dip.rs:surface}}
```

## When it moved

<figure class="drawing">
<svg viewBox="0 0 620 212" role="img" aria-label="Large earthquakes of the Büyük Menderes graben: 1653 and 1899">
<path d="M30 120H590" stroke="var(--fg)" fill="none"/>
<path d="M119 120V92" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="119" cy="120" r="14" fill="var(--quake)" fill-opacity="0.75"/>
<text x="119" y="74" text-anchor="middle" font-weight="bold">1653</text>
<text x="119" y="88" text-anchor="middle">Menderes · 6.7 to 7.5</text>
<path d="M484 120V144" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="484" cy="120" r="10" fill="var(--quake)" fill-opacity="0.75"/>
<text x="484" y="148" text-anchor="middle" font-weight="bold">1899</text>
<text x="484" y="162" text-anchor="middle">Aydın–Denizli · 6.8</text>
</svg>
<figcaption>Two large ones in the southern valley. Magnitudes are estimates, and for 1653 they differ widely.</figcaption>
</figure>

The Büyük Menderes graben is about 140 km long and dates from the early Miocene. In 1899 its
northern boundary fault, described as a low-angle south-dipping normal fault, broke some 50 to
70 km of surface with up to 3 m of drop. Over a thousand people died, and water-logged ground
turned to liquid.

**What the model lacks.** It is elastic: each earthquake's movement is added to the last with no
erosion, sediment or slow relaxation of the crust, all of which shape a real valley. Its faults are
straight; low-angle ones are thought to curve.

## Where this comes from

Wikipedia's articles on the Büyük Menderes Graben and the 1899 Aydın–Denizli earthquake (read
December 2026). Fault sizes in the demo are assumptions.

## Exercises

1. Why does stretching make valleys and squeezing make mountains?
2. A valley floor has dropped 2 km in 5 million years. How many 1.5 m earthquakes is that, and how
   far apart?
3. Why is the soft fill of a graben a second hazard?
