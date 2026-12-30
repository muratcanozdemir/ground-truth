# Samos and İzmir: far away, and hit hard

On the afternoon of 30 October 2020 a fault broke under the sea north of Samos. Turkey's disaster
agency put it at magnitude 6.6, the Kandilli Observatory at 6.9 and the USGS at 7.0. Some 70 km away, in the İzmir district of Bayraklı,
buildings fell. Much nearer, on the coast at Sığacık, the sea came into the town. Two different
waves did this: one through the ground, one across the water.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/site.js"></script>
<script type="module" src="demo/tsunami.js"></script>

<div class="demo map-demo" data-bounds="25.6,37.3,28.8,39.0" data-since="2020" data-until="2020" data-marks='[[27.17,38.46,"Bayraklı","right"],[26.79,38.19,"Sığacık","left"],[26.83,37.75,"Samos","below"],[27.26,37.86,"Kuşadası","right"]]' aria-label="The coast of İzmir and Samos: faults and the 2020 earthquake">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 6 and over in 2020 · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

## The ground: Bayraklı

<figure class="drawing">
<svg viewBox="0 0 600 250" role="img" aria-label="Bar chart: in Bayraklı, 72 km from the earthquake, the station on soil recorded almost twice the acceleration of the station on rock">
<text x="150" y="16" text-anchor="end" font-weight="bold">Station, distance, Vs30</text>
<text x="160" y="16" text-anchor="start" font-weight="bold">Peak horizontal acceleration</text>
<text x="150" y="39" text-anchor="end" font-weight="bold">Kuşadası</text>
<text x="150" y="53" text-anchor="end">43 km · 369 m/s</text>
<rect x="160" y="32" width="322" height="20" rx="3" fill="var(--calm)"/>
<text x="488" y="47" text-anchor="start">0.18 g</text>
<text x="150" y="75" text-anchor="end" font-weight="bold">Çeşme</text>
<text x="150" y="89" text-anchor="end">58 km · 532 m/s</text>
<rect x="160" y="68" width="268" height="20" rx="3" fill="var(--water)"/>
<text x="434" y="83" text-anchor="start">0.15 g</text>
<text x="150" y="111" text-anchor="end" font-weight="bold">Karşıyaka</text>
<text x="150" y="125" text-anchor="end">69 km · 131 m/s</text>
<rect x="160" y="104" width="270" height="20" rx="3" fill="var(--quake)"/>
<text x="436" y="119" text-anchor="start">0.15 g</text>
<text x="150" y="147" text-anchor="end" font-weight="bold">Karşıyaka</text>
<text x="150" y="161" text-anchor="end">70 km · 145 m/s</text>
<rect x="160" y="140" width="200" height="20" rx="3" fill="var(--quake)"/>
<text x="366" y="155" text-anchor="start">0.11 g</text>
<text x="150" y="183" text-anchor="end" font-weight="bold">Bayraklı, soil</text>
<text x="150" y="197" text-anchor="end">72 km · 196 m/s</text>
<rect x="160" y="176" width="191" height="20" rx="3" fill="var(--quake)"/>
<text x="357" y="191" text-anchor="start">0.11 g</text>
<text x="150" y="219" text-anchor="end" font-weight="bold">Bayraklı, rock</text>
<text x="150" y="233" text-anchor="end">73 km · 836 m/s</text>
<rect x="160" y="212" width="101" height="20" rx="3" fill="var(--water)"/>
<text x="267" y="227" text-anchor="start">0.06 g</text>
</svg>
<figcaption>Six stations, nearest first. Orange: soft ground; green: stiff soil; blue: stiff or rock. Look at the last two, side by side in Bayraklı.</figcaption>
</figure>

Shaking usually fades with distance, and in Bayraklı's rock it had: 0.06 g. On the soft ground
beside it, it was nearly double. The soil station showed a clear amplification of slow swaying,
periods up to 1.5 s, that the rock station did not. That range takes in the periods at which
buildings of roughly 7 to 12 storeys sway.

Under Bayraklı lie alternating layers of clay, silt, sand and gravel. The water table is 1 to 3 m
down, and firm bedrock is reported at **1100 to 1200 m**. The reconnaissance team found long-period
shaking two to five times that of nearby stiffer sites.

<div class="demo site-demo" data-band="0.67,1.25">
<canvas class="plot spectrum" role="img" aria-label="Ground amplification against frequency, with the building's frequency marked"></canvas>
<dl class="numbers"></dl>
<p>
<label>Soft ground, depth <input type="range" data-name="depth" min="20" max="300" step="5" value="80"> <output></output></label>
<label>Shear speed <input type="range" data-name="speed" min="150" max="600" step="10" value="300"> <output></output></label>
<label>Storeys <input type="range" data-name="storeys" min="1" max="15" step="1" value="10"> <output></output></label>
</p>
</div>

The green band is where the measured shaking was amplified most, periods of 0.8 to 1.5 s. The
80 m and 300 m/s the demo starts with were **chosen to ring inside it**. The real column is over
a kilometre deep and has many layers, and published models find that the shape of the basin adds
to what any single column gives.

## The water: Sığacık

A normal fault drops the sea floor on one side. The water above drops with it, and that dent
travels as a long wave. In water of depth $h$ it moves at $\sqrt{g h}$: over 200 km an hour in
300 m of water. As the sea gets shallow it slows, bunches up and grows.

<div class="demo tsunami-demo">
<canvas class="ground" role="img" aria-label="A cut through the sea, with the wave moving from the fault to the shore"></canvas>
<canvas class="curve" role="img" aria-label="Water level at the shore against time"></canvas>
<dl class="numbers"></dl>
<p>
<label>Depth of the sea <input type="range" data-name="deep" min="100" max="900" step="50" value="500"> <output></output></label>
<label>Width of the shallows <input type="range" data-name="shelf" min="4" max="28" step="2" value="14"> <output></output></label>
<label>Drop of the floor <input type="range" data-name="drop" min="0.2" max="2" step="0.1" value="1"> <output></output></label>
<button type="button" class="pause">Pause</button>
</p>
</div>

1. **Watch the shore.** The sea withdraws first, because the side of the floor nearer to it fell.
2. **Deepen the sea.** The wave arrives sooner.
3. **Widen the shallows** and watch its height change.

<figure class="drawing">
<svg viewBox="0 0 600 232" role="img" aria-label="Tsunami heights: 2.31 m of water in Sığacık Bay, run-up of 3.82 m at Akarca, about 1 m at Kuşadası">
<path d="M20 190H580" stroke="var(--fg)" stroke-width="1" fill="none"/>
<path d="M80 190 v-67 q20 -22 40 0 t40 0 V190 z" fill="var(--water)" fill-opacity="0.6"/>
<text x="120" y="99" text-anchor="middle" font-weight="bold">2.31 m</text>
<text x="120" y="208" text-anchor="middle" font-weight="bold">Sığacık</text>
<text x="120" y="224" text-anchor="middle">highest water</text>
<path d="M260 190 v-120 q20 -22 40 0 t40 0 V190 z" fill="var(--quake)" fill-opacity="0.6"/>
<text x="300" y="46" text-anchor="middle" font-weight="bold">3.82 m</text>
<text x="300" y="208" text-anchor="middle" font-weight="bold">Akarca</text>
<text x="300" y="224" text-anchor="middle">run-up on land</text>
<path d="M440 190 v-21 q20 -22 40 0 t40 0 V190 z" fill="var(--calm)" fill-opacity="0.6"/>
<text x="480" y="145" text-anchor="middle" font-weight="bold">1 m</text>
<text x="480" y="208" text-anchor="middle" font-weight="bold">Kuşadası Davutlar</text>
<text x="480" y="224" text-anchor="middle">water rose about</text>
</svg>
<figcaption>What the survey teams measured along the coast. In Sığacık the water reached 415 m inland.</figcaption>
</figure>

The solver is the pair of long-wave equations, stepped along one line:

```rust,ignore
{{#include ../crates/mech/src/tsunami.rs:step}}
```

It is checked against the long-wave speed, against Green's law (a wave climbing gently grows as
$h^{-1/4}$), and for keeping all its water at a wall.

**What it cannot do.** It runs along one line, so it cannot show a bay gathering a wave into one
corner. It ends at a wall, so it cannot run up the land. Its sea floor and fault are round numbers,
not a survey. Do not compare its heights with the measured ones as if they were a forecast.

## Where this comes from

- Middle East Technical University Earthquake Engineering Research Center, "The October 30, 2020
  İzmir-Seferihisar offshore (Samos) earthquake: reconnaissance observations and findings",
  report METU/EERC 2020-03. Stations, soil description and tsunami survey are from it.

## Exercises

1. How long does a long wave take to cross 30 km of water 300 m deep?
2. A wave 0.3 m high passes from 400 m of water into 4 m. How high does Green's law make it, and
   why should you not trust the answer all the way in?
3. Why might a ten-storey building be shaken harder than a two-storey one on the same street?
