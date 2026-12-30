# Wedges

A bulldozer's blade drives a heap of soil before it. The heap takes a wedge shape, keeps that shape
as it grows, and is cut by sloping slip surfaces. Where one plate drives under another, the
sediment scraped off does the same across a hundred kilometres. Taiwan's mountains are one such
heap.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/wedge.js"></script>

## Push sand

A wall pushes a layer of grains. They were laid flat, in coloured bands.

<div class="demo sand-demo">
<p>
<button type="button" data-scene="box" aria-pressed="true">A box of sand</button>
<button type="button" data-scene="mountain" aria-pressed="false">A mountain belt</button>
</p>
<canvas class="sand" role="img" aria-label="Grains pushed by a wall"></canvas>
<dl class="numbers"></dl>
<p>
<button type="button" class="run">Push</button>
<button type="button" class="finish">Skip to the end</button>
<button type="button" class="reset">Start again</button>
<label>Friction on the base <input type="range" data-name="base" min="0.1" max="0.7" step="0.1" value="0.5"> <output></output></label>
</p>
</div>

1. **Push.** The bands fold and break next to the wall first, then the wedge grows forward.
2. **Make the base rougher.** The wedge stands taller and shorter.
3. **Switch to the mountain belt.** Nothing moves differently: only the scale bar changes.

That last step is the point. Sand without cohesion has friction angles but **no length of its
own**, so a box of it is a fair model of a mountain belt. M. King Hubbert put this on a firm
footing in 1937, and geologists have been pushing sandboxes since. Rock does have cohesion, but by
chapter 3's argument it matters less the bigger the structure.

Each grain obeys two rules: overlapping grains push apart, and sliding is resisted up to friction's
limit.

```rust,ignore
{{#include ../crates/mech/src/wedge.rs:contact}}
```

## The critical taper

Suppose the wedge is on the point of failure everywhere, and also on the point of sliding on its
base. Push harder and it can do neither more nor less, so it holds one shape. Too thin, and it
cannot slide, so it shortens and thickens. Too thick, and it spreads. The surface slope $\alpha$
and base dip $\beta$ settle where

$$\alpha + \beta = \psi_b - \psi_0$$

with $\psi_b$ and $\psi_0$ the angles between the largest compression and the base, and the
surface. Both follow from the friction angles and the pore pressure through Mohr's circle. For a
thin wedge in dry conditions it reduces to

$$\alpha + \beta \approx \frac{\beta + \mu_b}{1 + 2/(\csc\varphi - 1)}$$

F. A. Dahlen gave the exact form for wedges without cohesion in 1984:

```rust,ignore
{{#include ../crates/mech/src/wedge.rs:taper}}
```

<div class="demo taper-demo">
<p>
<button type="button" data-preset="board" aria-pressed="true">Dry sand on a board</button>
<button type="button" data-preset="taiwan" aria-pressed="false">Taiwan</button>
<button type="button" data-preset="sea" aria-pressed="false">Under the sea</button>
</p>
<canvas class="taper" role="img" aria-label="The wedge at its critical taper"></canvas>
<dl class="numbers"></dl>
<p>
<label>Friction angle <input type="range" data-name="friction" min="20" max="50" step="0.1" value="30"> <output></output></label>
<label>Base friction angle <input type="range" data-name="base" min="0" max="50" step="0.1" value="17"> <output></output></label>
<label>Base dip <input type="range" data-name="dip" min="0" max="10" step="0.5" value="0"> <output></output></label>
<label>Pore pressure ratio <input type="range" data-name="pore" min="0" max="0.95" step="0.01" value="0"> <output></output></label>
<label><input type="checkbox" data-name="cover"> Under water</label>
</p>
</div>

Raise the pore pressure, here the same inside the wedge and on its base, and the taper thins: dry
sand on a board holds about 6°, and at a ratio of 0.9 only 1.5°. A dipping base or water above
softens the effect. In nature the pressure along the base can be higher still than inside, which
makes the base very weak. That is how very thin sheets of rock travel very far, a puzzle that
M. King Hubbert and W. W. Rubey used pore pressure to solve in 1959.

The Taiwan preset follows D. Davis, J. Suppe and F. A. Dahlen's 1983 study: friction coefficients
1.03 within and 0.85 on the base. The dip of 6° and pore pressure ratio of 0.7 are round values, and
with them the surface slope comes out at a few degrees.

## What the model leaves out

- **The grains are a sketch.** About 1,300 flat discs that cannot turn, two dimensions, and contact
  rules far simpler than real sand. They are not fitted to the theory, so do not expect the slope
  in the box to equal the slope below.
- **Cohesion, and rock that weakens** once broken, which sharpen real thrust faults.
- **Erosion and deposition,** which in Taiwan remove material about as fast as it arrives and so
  shape the whole belt.
- **The plate bending under the load:** chapter 1 again.

## Checks

The taper is compared with two limits, a frictionless base and the thin-wedge formula, and the Taiwan
values are checked to give a slope of 2° to 4°. The grains are only checked to behave as a wedge should: piling against the wall, and
higher on a rougher base.

## Exercises

1. What taper can a wedge hold on a level base without friction, and why?
2. Set the base friction equal to the wedge's. What does the taper become for $\beta = 0$?
3. Choose dry sand on a board and tick *Under water*: the pore pressure rises, yet the taper does
   not change. Why?
