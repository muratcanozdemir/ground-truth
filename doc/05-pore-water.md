# Pore water

Put an embankment on soft clay and it goes on sinking for years. Pump water down a deep well and,
months later and kilometres away, a fault moves. Both are waiting for water to get through rock.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/pore.js"></script>

## Effective stress

Ground is a skeleton of grains with water between. Squeeze it and both take part of the load. Karl
Terzaghi's principle is that only the part the **skeleton** carries deforms it and gives it
friction:

$$\sigma' = \sigma - p$$

the **effective stress** is the total stress less the pore pressure $p$. Raise $p$ and you have
taken weight off every contact between grains, without moving anything.

## Waiting for water to leave

Load clay suddenly and at first the water, which hardly compresses, takes it all. The excess
pressure then drives water out; as it goes, the skeleton takes over and the ground settles.

<div class="demo clay-demo">
<p>
<button type="button" data-scene="layer" aria-pressed="true">Clay under an embankment</button>
<button type="button" data-scene="basin" aria-pressed="false">A basin of mud</button>
</p>
<canvas class="ground" role="img" aria-label="A clay layer with standpipes showing pore pressure"></canvas>
<canvas class="curve" role="img" aria-label="Settlement against time"></canvas>
<dl class="numbers"></dl>
<p>
<label>Time <input type="range" data-name="time" min="0" max="120" step="1" value="50"> <output></output></label>
<button type="button" class="play">Play</button>
</p>
<p>
<label>Build the load over <input type="range" data-name="ramp" min="0" max="1" step="0.05" value="0"> <output></output></label>
<label><input type="checkbox" data-name="both"> Sand underneath</label>
</p>
</div>

1. **Play it.** The pressure falls first next to the drain, and last far from it.
2. **Put sand underneath.** Water now leaves both ways, and everything happens four times sooner.
3. **Switch to the basin,** a hundred times thicker. Each moment comes ten thousand times later.

### The equation

Water flows down the pressure gradient (**Darcy's law**), and what leaves a slice is the volume the
slice loses (**conservation of mass**). Together:

$$\frac{\partial p}{\partial t} = c_v\,\frac{\partial^2 p}{\partial z^2}$$

a **diffusion equation**. $c_v$, the coefficient of consolidation, is large for ground that lets
water through easily and is stiff. Time enters only through

$$T_v = \frac{c_v t}{H^2}$$

with $H$ the longest path to a drain. That square is the scaling law: **twice the thickness takes
four times as long**.

The solver steps the pressure forward, each point tied to its neighbours' new values:

```rust,ignore
{{#include ../crates/mech/src/diffusion.rs:step}}
```

## Waiting for water to arrive

Now run it the other way. Hold a high pressure at one place, and it creeps outward. Somewhere a
fault, or a weak seam, is already carrying shear stress. It does not need pushing harder. Its
friction is $\mu\sigma'$, and pressure lowers $\sigma'$ until the friction no longer suffices:
chapter 3's Mohr circle, slid to the left.

<div class="demo well-demo">
<p>
<button type="button" data-scene="dam" aria-pressed="true">A reservoir and a dam's foundation</button>
<button type="button" data-scene="fault" aria-pressed="false">A deep well and a fault</button>
</p>
<canvas class="line" role="img" aria-label="Pressure spreading towards a fault"></canvas>
<dl class="numbers"></dl>
<p>
<label>Time <input type="range" data-name="time" min="0" max="120" step="1" value="30"> <output></output></label>
<button type="button" class="play">Play</button>
</p>
<p>
<label>Strength already used <input type="range" data-name="close" min="0.5" max="0.98" step="0.01" value="0.85"> <output></output></label>
<label>Pressure at the source <input type="range" data-name="push" min="0.05" max="0.6" step="0.01" value="0.3"> <output></output></label>
</p>
</div>

Here $p(d,t) = p_0\,\mathrm{erfc}\left(d / 2\sqrt{ct}\right)$, so the time to reach a distance $d$
again grows as $d^2$. A fault already close to failure needs very little.

This is not hypothetical. Injection of waste fluid at the Rocky Mountain Arsenal near Denver set
off earthquakes in the 1960s, and an experiment at the Rangely oil field in Colorado then turned
small earthquakes on and off by raising and lowering the pressure.

## What the model leaves out

- **One direction of flow.** Real ground drains sideways too, often much faster along its layers.
- **Constant properties.** Clay grows stiffer and less permeable as it squeezes, and goes on
  creeping after the pressure has gone.
- **The rock does not react.** Pressure and deformation act on each other (poroelasticity). Stress
  changes travel ahead of the water and can matter as much.
- **A fault is not a point.** Whether a slip stays small or grows is the business of chapter 4.
- **The values** for both sites are round, plausible numbers, not measurements of any place.

## Checks

The solver is compared with Terzaghi's series solution (half the settlement at $T_v = 0.197$, nine
tenths at $0.848$), and for injection with the $\mathrm{erfc}$ solution.

## Exercises

1. A 4 m clay layer drains both ways and has $c_v = 2$ m²/year. When is it 90 % settled?
2. Why do builders put vertical drains into soft clay before loading it?
3. An injection starts to shake a fault 1 km away after a month. When would a fault 4 km away
   feel it?
4. Why can *lowering* a reservoir quickly make a dam's upstream slope slide?
