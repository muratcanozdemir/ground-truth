# Bending on a foundation

A concrete ground slab carries a heavy wall on a bed of sand. A volcanic ridge sits on the floor
of the Pacific. One is measured in metres and the other in hundreds of kilometres, and they bend in
the same shape.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/bending.js"></script>

## Play with it

<div class="demo beam">
<p class="scenes">
<button type="button" data-scene="slab" aria-pressed="true">Ground slab on sand</button>
<button type="button" data-scene="ocean" aria-pressed="false">Ocean plate under a ridge</button>
</p>
<canvas class="section" role="img" aria-label="Cross-section of the bent plate"></canvas>
<canvas class="plot moment" role="img" aria-label="Bending moment along the plate"></canvas>
<canvas class="plot shear" role="img" aria-label="Shear force along the plate"></canvas>
<dl class="numbers"></dl>
<fieldset>
<legend>Shape: kept when you switch scale</legend>
<label>Plate length <input type="range" data-shape="length" min="1" max="14" step="0.1" value="8"> <output></output></label>
<label>Load position <input type="range" data-shape="centre" min="0" max="1" step="0.005" value="0.5"> <output></output></label>
<label>Load half-width <input type="range" data-shape="half" min="0.05" max="1.5" step="0.05" value="0.4"> <output></output></label>
<button type="button" class="edge">Move the load to the edge</button>
</fieldset>
<fieldset>
<legend>Materials: each scale has its own</legend>
<label><span></span> <input type="range" data-material="pressure"> <output></output></label>
<label><span></span> <input type="range" data-material="thickness"> <output></output></label>
<label><span></span> <input type="range" data-material="foundation"> <output></output></label>
</fieldset>
</div>

Drag along the cross-section to move the load. Then try these.

1. **Switch scale.** The picture stays put. The scale bar, the sag and the forces change by orders
   of magnitude.
2. **Shorten the plate to 1.** It nearly stops bending and just sinks. Now lengthen it to 14: far from
   the load, it barely knows the load is there.
3. **Find the bulge.** On a long plate the ground *rises* a little on each side of the load.
4. **Move the load to the edge.** The plate sags much further, and the bulge grows.
5. **Make the plate thinner.** The sag does not change at all. The sliders hold the load at the
   same number of flexural lengths, so in metres the load and the dip have both become narrower.
   The stress still climbs.

## Where the equation comes from

Take a strip of the plate, one metre wide into the page. Let $w(x)$ be its deflection, positive
downward. Cut out a slice of length $dx$. On it act the load $q$ pushing down, the
foundation pushing up with a pressure $kw$, and on its two cut faces a **shear force** $V$
and a **bending moment** $M$.

The slice does not accelerate, so forces and moments balance:

$$\frac{dV}{dx} = kw - q, \qquad \frac{dM}{dx} = V$$

That is conservation of momentum, with nothing moving. It says nothing about what the plate is made
of. For that we need the constitutive law. An elastic plate resists being curved, in proportion to
the curvature:

$$M = -D\,\frac{d^2w}{dx^2}, \qquad D = \frac{E h^3}{12(1-\nu^2)}$$

$D$ is the **flexural rigidity**: $E$ is Young's modulus, $\nu$ Poisson's ratio and
$h$ the thickness. Note the cube. A plate twice as thick is eight times as stiff in bending.
Put the three together:

$$D\,\frac{d^4w}{dx^4} + k\,w = q$$

## One length rules it

Away from the load, $q = 0$, and the solutions are waves that die away:
$e^{\pm x/\alpha}\cos(x/\alpha)$ and $e^{\pm x/\alpha}\sin(x/\alpha)$, where

$$\alpha = \left(\frac{4D}{k}\right)^{1/4}$$

is the **flexural length**. It weighs the stiffness of the plate against that of what holds it up.
Now measure $x$ in units of $\alpha$, $X = x/\alpha$, and $w$ in units of
$q/k$, the sag there would be if the load covered everything, $W = wk/q$:

$$\frac{d^4W}{dX^4} + 4W = 4 \quad\text{where loaded, 0 elsewhere}$$

Every material has dropped out. What is left is geometry: the length of the plate, the place of the
load and its width, all in flexural lengths. Two problems that agree on those three numbers have
**the same solution**. That is why the picture did not move when you switched scale.

The solver works on exactly this form. It finds the deflection with the least energy of bending
plus foundation, less the work done by the load:

```rust,ignore
{{#include ../crates/mech/src/beam.rs:assemble}}
```

It is checked against M. Hetényi's exact solutions for long and semi-infinite beams on elastic
foundations.

## What a designer reads off it

**Bending stress.** The moment stretches one face of the plate and squeezes the other, with a
largest stress of $\sigma = 6|M|/h^2$. Where $M$ is positive the *bottom* is in tension.

- In the slab the stress is a few megapascals. Plain concrete cracks in tension at about that, so
  the slab needs steel, and it needs it near the bottom under the wall.
- In the ocean plate the same formula gives hundreds of megapascals. Rock cannot carry that everywhere: it
  cracks near the surface and creeps deeper down. The real plate is weaker where it is bent hardest.

The shape carried across the scales. The **strength did not**: it does not grow with the problem,
while the moment does. This returns in later chapters.

**Bearing pressure.** The foundation pushes back with $kw$. Its largest value, under the load,
is what decides whether the sand itself is overloaded.

## What the model leaves out

**Sand is not a bed of springs.** Here each point of the foundation answers only for itself (a
*Winkler* foundation). Real soil spreads stress sideways, so a neighbour settles too. Worse,
$k$ is not a property of the sand alone: it depends on how wide the loaded area is, as Karl
Terzaghi stressed in 1955. These springs also *pull* when the plate lifts, which sand cannot.

**The mantle is nearly one.** Over geological time the mantle flows, so under the plate it acts as
a fluid. Where the plate sags by $w$, it displaces mantle and is pushed back by buoyancy:
$k = (\rho_m - \rho_i)\,g$, with $\rho_m$ the density of the mantle and $\rho_i$ of
whatever fills the dip from above, water or rock debris. The crude soil model is a much better
ocean model.

**Also left out:**

- The slab's own weight. Spread evenly, it sinks the slab without bending it.
- The third dimension. This is a strip of an endlessly long wall or ridge. A single volcano bends
  the plate in a dish, and by less.
- Time and failure. $h$ for the ocean plate is an **effective elastic thickness**: the
  thickness of an ideal elastic plate that would bend as observed. It is fitted, not measured.
- Thinness. The theory wants $\alpha$ much larger than $h$. Here it is only a few times
  larger, which is usable but not exact.

## Where the numbers come from

| Quantity | Used here | Source |
|---|---|---|
| Sand stiffness $k$ | 10 to 80 MN/m³ | J. E. Bowles's table for medium dense sand, about 9.6 to 80, as reproduced in [the Straus7 help](https://www.strand7.com/straus7r3help/Content/Topics/SpecialTopics/SpecialModulusSubgradeReaction.htm). A rough guide, not a design value |
| Concrete $E$, $\nu$ | 30 GPa, 0.2 | usual textbook values |
| Elastic thickness under Hawaii | 30 km, adjustable 15 to 45 | published fits differ: 40 km in [Watts and ten Brink (1989)](https://doi.org/10.1029/JB094iB08p10473), about 27 km in [Cilli and others (2023)](https://doi.org/10.1029/2023JB026577) |
| Lithosphere $E$, $\nu$, mantle density | 70 GPa, 0.25, 3300 kg/m³ | usual textbook values, as in Turcotte and Schubert's *Geodynamics* |
| Density of the fill | 1030 (water) to 2800 (rock) kg/m³ | the default, 2700, is the average that Cilli and others fitted around Hawaii |

This page is for understanding, not for design.

## Exercises

1. From the dimensionless equation, what is $W$ far inside a very wide load? Check it with the
   demo.
2. $\alpha$ grows as $h^{3/4}$. By what factor must an ocean plate thicken to double the
   width of the dip around a ridge?
3. Set the ocean fill to water, then to rock. Which gives the wider dip, and why?
4. Put the load at the edge. How much further does it sag than in the middle? (For a narrow load
   on a long plate, the exact answer is four times.)
