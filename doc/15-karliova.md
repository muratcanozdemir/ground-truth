# Karlıova and Yedisu: where the faults meet

At Karlıova, in Bingöl province, Turkey's two great faults meet. Arabia is pushing north into
Eurasia, and Anatolia is being squeezed out of the way, westward. The North Anatolian Fault is one
side of the escaping wedge, the East Anatolian Fault the other.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/budget.js"></script>

<div class="demo map-demo" data-bounds="38.6,38.3,42.4,40.4" data-since="1966" data-until="1966" data-marks='[[41.0, 39.3, "Karlıova", "right"], [40.54, 39.4, "Yedisu", "above"], [41.57, 39.17, "Varto", "below"], [39.5, 39.75, "Erzincan", "above"], [40.5, 38.89, "Bingöl", "below"]]' aria-label="Around Karlıova: active faults and earthquakes">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 6 and over, 1966 (Varto) · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

<figure class="drawing">
<svg viewBox="0 0 600 270" role="img" aria-label="Schematic: Anatolia is squeezed out westward between Eurasia and Arabia, along the North and East Anatolian faults that meet at Karlıova">
<path d="M40 60L300 130L560 200" stroke="var(--quake)" stroke-width="5" fill="none"/>
<path d="M300 130L120 240" stroke="var(--quake)" stroke-width="5" fill="none"/>
<text x="330" y="50" text-anchor="middle" font-weight="bold">Eurasia</text>
<text x="120" y="160" text-anchor="middle" font-weight="bold">Anatolia</text>
<text x="360" y="240" text-anchor="middle" font-weight="bold">Arabia</text>
<text x="40" y="45" text-anchor="start">North Anatolian Fault</text>
<text x="100" y="260" text-anchor="start">East Anatolian Fault</text>
<circle cx="300" cy="130" r="8" fill="var(--fg)"/>
<text x="312" y="122" text-anchor="start">Karlıova</text>
<path d="M190 185L110 195" stroke="var(--water)" stroke-width="3"/><polygon points="110,195 121,199 120,188" fill="var(--water)"/>
<path d="M370 215L355 165" stroke="var(--water)" stroke-width="3"/><polygon points="355,165 353,177 363,174" fill="var(--water)"/>
</svg>
<figcaption>A sketch, not to scale. Arabia pushes north; Anatolia escapes west (arrows relative to Eurasia) between two faults that meet at Karlıova.</figcaption>
</figure>

A corner like this cannot be tidy. The two faults slip in opposite senses, and the ground around the
junction is broken into many short faults. Varto, just east of it, was hit in 1966 (Mw 6.8, about
2,400 to 3,000 dead).

<figure class="drawing">
<svg viewBox="0 0 620 212" role="img" aria-label="Large earthquakes near Karlıova since 1784">
<path d="M30 120H590" stroke="var(--fg)" fill="none"/>
<path d="M68 120V92" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="68" cy="120" r="14" fill="var(--quake)" fill-opacity="0.75"/>
<text x="68" y="74" text-anchor="start" font-weight="bold">1784</text>
<text x="68" y="88" text-anchor="start">Yedisu · 7.6</text>
<path d="M378 120V144" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="378" cy="120" r="16" fill="var(--quake)" fill-opacity="0.75"/>
<text x="378" y="148" text-anchor="middle" font-weight="bold">1939</text>
<text x="378" y="162" text-anchor="middle">Erzincan · 7.8</text>
<path d="M398 120V58" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="398" cy="120" r="12" fill="var(--quake)" fill-opacity="0.75"/>
<text x="398" y="40" text-anchor="middle" font-weight="bold">1949</text>
<text x="398" y="54" text-anchor="middle">Karlıova · 7.1</text>
<path d="M432 120V178" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="432" cy="120" r="10" fill="var(--quake)" fill-opacity="0.75"/>
<text x="432" y="182" text-anchor="middle" font-weight="bold">1966</text>
<text x="432" y="196" text-anchor="middle">Varto · 6.8</text>
</svg>
<figcaption>Near the junction. Circle size follows magnitude.</figcaption>
</figure>

## The Yedisu gap

West of Karlıova, the Yedisu stretch of the North Anatolian Fault lies between the junction and the
rupture of 1939. It broke in 1784 (Ms 7.6). The sources then disagree:

- One account says it **has not broken since 1784**, and cites a 2013 estimate of about 2.67 m of
  slip owed, enough for up to Mw 7.5.
- Another says that in **1949** the Karlıova earthquake (Mw 7.1) broke its eastern part.

Choose each in turn:

<div class="demo budget-demo" data-stretches='[["Yedisu, quiet since 1784", 75, 12, 1784], ["Yedisu, broken in 1949", 75, 12, 1949]]'>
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

The rate the demo starts with, 12 mm a year, is what 2.67 m in 229 years implies. GPS rates quoted
for the eastern part of the fault are higher, about 16 mm a year: try that too.

```rust,ignore
{{#include ../crates/mech/src/budget.rs:budget}}
```

The difference between the two readings is large: three times the slip, and about a third of a unit
of magnitude. Arithmetic cannot settle it. Trenches across the fault, and old descriptions of
damage, can.

## Two loads on one corner

[The march west](13-march.md) showed 1939 adding stress beyond its eastern end, toward this
stretch. The 2023 earthquakes, on the East Anatolian Fault's other end, are a later story.

## Where this comes from

Wikipedia's articles on the 1784, 1949 and 1966 earthquakes and on the North Anatolian Fault (read
December 2026). The 75 km length is an assumption of this page.

## Exercises

1. Why must two faults that bound an escaping wedge slip in opposite senses?
2. A stretch owes 2.67 m after 229 years. What rate is that?
3. What would a trench across the fault need to show to decide between 1784 and 1949?
