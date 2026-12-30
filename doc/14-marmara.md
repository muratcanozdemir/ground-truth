# The Marmara gap

South of İstanbul the North Anatolian Fault runs under the Sea of Marmara. West of it, 1912 broke
the fault at Ganos. East of it, 1999 broke it at İzmit. The stretch between has not had a large
earthquake since the eighteenth century, and about sixteen million people live beside it.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/map.js"></script>
<script type="module" src="demo/budget.js"></script>

<div class="demo map-demo" data-bounds="26.4,39.9,30.4,41.6" data-since="2025" data-until="2025" data-marks='[[28.98, 41.02, "İstanbul", "above"], [27.2, 40.7, "Ganos", "below"], [28.14, 40.84, "2025", "below"], [29.9, 40.75, "İzmit", "below"]]' aria-label="The Sea of Marmara: active faults and earthquakes">
<div class="map"></div>
<p class="key"><span class="dot"></span> magnitude 6 and over, those of 2025 · <span class="dot past"></span> other years since 1900 · lines: active faults (GEM, CC BY-SA 4.0).</p>
<p class="said" aria-live="polite"></p>
</div>

<figure class="drawing">
<svg viewBox="0 0 620 212" role="img" aria-label="Large earthquakes around the Sea of Marmara since 1509">
<path d="M30 120H590" stroke="var(--fg)" fill="none"/>
<path d="M49 120V92" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="49" cy="120" r="12" fill="var(--quake)" fill-opacity="0.75"/>
<text x="49" y="74" text-anchor="start" font-weight="bold">1509</text>
<text x="49" y="88" text-anchor="start">Constantinople · 7.2</text>
<path d="M301 120V144" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="301" cy="120" r="12" fill="var(--quake)" fill-opacity="0.75"/>
<text x="301" y="148" text-anchor="middle" font-weight="bold">1766</text>
<text x="301" y="162" text-anchor="middle">İstanbul · 7.1</text>
<path d="M444 120V58" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="444" cy="120" r="14" fill="var(--quake)" fill-opacity="0.75"/>
<text x="444" y="40" text-anchor="middle" font-weight="bold">1912</text>
<text x="444" y="54" text-anchor="middle">Mürefte · 7.4</text>
<path d="M530 120V178" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="530" cy="120" r="14" fill="var(--quake)" fill-opacity="0.75"/>
<text x="530" y="182" text-anchor="middle" font-weight="bold">1999</text>
<text x="530" y="196" text-anchor="middle">İzmit · 7.6</text>
<path d="M555 120V92" stroke="var(--fg)" stroke-opacity="0.4"/>
<circle cx="555" cy="120" r="8" fill="var(--quake)" fill-opacity="0.75"/>
<text x="555" y="74" text-anchor="end" font-weight="bold">2025</text>
<text x="555" y="88" text-anchor="end">Silivri · 6.2</text>
</svg>
<figcaption>The large ones around the Sea of Marmara. Circle size follows magnitude. 1912 broke the western end and 1999 the eastern.</figcaption>
</figure>

## Two reasons to watch it

**It was loaded.** [The march west](13-march.md) ends with stress added at the western end of the
1999 rupture, pointing into the sea.

**It is owed slip.** The two sides of the fault keep moving, some 16 to 24 mm a year by GPS further
east. A locked fault cannot follow, so the difference is stored until it slips:

$$M_0 = G \, L \, D \, s, \qquad M_w = \tfrac{2}{3}\,(\log_{10} M_0 - 9.05)$$

with $G$ the stiffness of rock, $L$ and $D$ the length and depth of the locked face, and $s$ the slip
owed.

<div class="demo budget-demo" data-stretches='[["Central Marmara, last broke 1766", 100, 20, 1766], ["Ganos, last broke 1912", 100, 20, 1912]]'>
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

1. **Start with the central stretch.** A few metres are owed: enough for magnitude 7 or more.
2. **Lower the share stored.** If part of the fault creeps, less builds up. How much creeps under
   the sea is a matter of research; the slider is there because this chapter does not know.
3. **Halve the length.** The magnitude drops by only 0.2. Breaking in two pieces still means two
   large earthquakes.

```rust,ignore
{{#include ../crates/mech/src/budget.rs:budget}}
```

## Did 2025 help?

On 23 April 2025 a magnitude 6.2 shock struck off Silivri, on the Marmara fault. It felt large. In
the budget it is small:

<figure class="drawing">
<svg viewBox="0 0 600 200" role="img" aria-label="Two squares whose areas compare the moment of a magnitude 7.4 earthquake with a magnitude 6.2 one, about 63 times smaller">
<rect x="120" y="20" width="150" height="150" fill="var(--quake)" fill-opacity="0.75"/>
<text x="195" y="190" text-anchor="middle" font-weight="bold">Mw 7.4</text>
<rect x="380" y="151" width="19" height="19" fill="var(--water)"/>
<text x="388" y="190" text-anchor="middle" font-weight="bold">Mw 6.2, 23 April 2025</text>
</svg>
<figcaption>Areas in proportion to seismic moment. It takes about sixty of the 2025 shock to make one magnitude 7.4.</figcaption>
</figure>

A shock like this releases little of what is owed, and it passes some stress to its neighbours. It
is not a safety valve.

## What can honestly be said

- A large earthquake on this stretch is **possible at any time**. That rests on the history, the
  loading and the neighbours, not on this page's arithmetic.
- **No one can say when.** The 1509 and 1766 shocks were 257 years apart; two dates do not make a
  clock.
- Published probabilities exist, such as a 64% chance of magnitude 7 or more near İstanbul before
  2030, as quoted by Wikipedia. They rest on assumptions about recurrence that are debated. This
  page computes no probability.

The budget assumes one slip rate, one depth and a fault that broke completely in 1766. All three are
uncertain.

## Where this comes from

Wikipedia's articles on the 1509, 1766, 1912 and 2025 earthquakes and on the North Anatolian Fault
(read December 2026). The GPS rates are those it cites from Tatar et al. (2012).

## Exercises

1. At 20 mm a year, how long does a locked fault take to owe 4 m?
2. Magnitude goes up by one. By what factor does the moment rise?
3. Why does a small earthquake on a locked fault not remove much of the hazard?
