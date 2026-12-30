# Friction and failure

Hold back a bank of sand with a board and take the board away: a wedge slides off along a tilted
plane. Stretch the Earth's crust, and it breaks along tilted planes too. One rule, written down for
soil, fixes the tilt of both.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/failure.js"></script>

## The rule

On any plane inside the ground there is a normal stress $\sigma$ pressing its two sides together,
and a shear stress $\tau$ trying to slide them. The **Mohr–Coulomb** rule says the plane slips when

$$\tau = c + \sigma \tan\varphi$$

where $c$ is the **cohesion**, what holds with nothing pressing, and $\varphi$ the **friction
angle**. All the planes through one point together trace a circle in $(\sigma, \tau)$, the **Mohr
circle**, which spans the smallest and largest stresses there. The ground stands while the circle
stays under the line.

## Squeeze it, stretch it

Under level ground the vertical stress is the weight above. The sideways stress is free to differ.
Change it until something gives.

<div class="demo push-demo">
<p>
<button type="button" data-scene="wall" aria-pressed="true">Behind a wall</button>
<button type="button" data-scene="crust" aria-pressed="false">In the crust</button>
</p>
<canvas class="mohr" role="img" aria-label="Mohr circle and strength line"></canvas>
<canvas class="block" role="img" aria-label="The block of ground, and the plane it slips on"></canvas>
<dl class="numbers"></dl>
<p>
<label>Stretch ← → squeeze <input type="range" data-name="squeeze" min="-1" max="1" step="0.05" value="0"> <output></output></label>
</p>
</div>

The circle touches the line when the sideways stress reaches

$$\sigma_h = K_a\,\sigma_v - \frac{2c\cos\varphi}{1+\sin\varphi} \quad\text{or}\quad
\sigma_h = \frac{1}{K_a}\left(\sigma_v + \frac{2c\cos\varphi}{1+\sin\varphi}\right),
\qquad K_a = \frac{1-\sin\varphi}{1+\sin\varphi}$$

The first is Rankine's **active** state, which a retaining wall must hold back. The second is the
**passive** state, met when a wall is pushed into the ground. The planes that slip are at
$45° + \varphi/2$ from level when stretched and $45° - \varphi/2$ when squeezed.

```rust,ignore
{{#include ../crates/mech/src/failure.rs:rankine}}
```

Geologists call these a **normal fault** and a **thrust fault**, and E. M. Anderson used the same
argument to explain why faults come in these families. With the vertical stress the largest you get
normal faults, steeper than 45°. With it the smallest, thrusts, flatter than 45°. With it in
between, the plates slide past each other on upright **strike-slip** faults.

## A slope

A slope needs no wall to push it: its own weight does. The demo looks for the circle along which it
would most readily slide, and reports the **factor of safety** $F$, the strength available over the
strength needed. Below 1, it goes.

<div class="demo slope-demo">
<p>
<button type="button" data-preset="cutting">A 10 m cutting</button>
<button type="button" data-preset="mountain">A 1 km mountain front</button>
</p>
<canvas class="slope" role="img" aria-label="A slope and its most dangerous slip circle"></canvas>
<dl class="numbers"></dl>
<p>
<label>Height <input type="range" data-name="height" min="0.7" max="3.3" step="0.1" value="1"> <output></output></label>
<label>Face angle <input type="range" data-name="angle" min="15" max="60" step="0.1" value="26.6"> <output></output></label>
<label>Cohesion <input type="range" data-name="cohesion" min="2.9" max="7" step="any" value="3.4771212547"> <output></output></label>
<label>Friction angle <input type="range" data-name="friction" min="10" max="45" step="0.1" value="19.6"> <output></output></label>
<label>Water, r<sub>u</sub> <input type="range" data-name="water" min="0" max="0.6" step="0.05" value="0"> <output></output></label>
</p>
</div>

1. **Change the height** and nothing else. This slope starts on the point of sliding: a little
   lower and it stands, higher and it fails more surely.
2. **Remove the cohesion,** by sliding it all the way down. The critical circle flattens into
   a thin skin, and $F = \tan\varphi / \tan\beta$, whatever the height.
3. **Add water.** Pore pressure carries part of the weight, so less of it presses the surfaces
   together. This is why slopes fail after rain, and it is the subject of chapter 5.

### How it is worked out

The sliding body is cut into upright slices. Each pushes with its weight along the circle and
resists with cohesion and friction. A. W. Bishop's simplification is to suppose that the forces
between neighbouring slices are level:

```rust,ignore
{{#include ../crates/mech/src/failure.rs:bishop}}
```

### What scale does

Friction grows with the weight pressing down, so it keeps pace with a bigger slope. Cohesion does
not. Only the group $c/\gamma H$ enters, and as $H$ grows it vanishes. A vertical face of clay can
stand a few metres high; nothing so weak makes a cliff a kilometre high. This is the
lesson of chapter 1 again: **strength does not grow with size**.

## What the model leaves out

- **One circle, in two dimensions.** Real slides follow weak seams, bedding and old faults, and
  have sides.
- **Failure all at once.** Every part of the surface is taken to reach its strength together.
  Brittle rock does not: it breaks progressively.
- **Cohesion and friction are not constants** of a material. They depend on its history, its water
  and the range of stress. Friction measured on rock surfaces is remarkably uniform, but the
  cohesion of a whole mountainside is little better than an estimate.
- **The mountain preset** is an illustration with round numbers, not any real mountain.

## Check

The search is compared with a published test case: problem 1(a) of the ACADS study, a 10 m slope at
2 to 1, with $c' = 3$ kPa, $\varphi' = 19.6°$ and 20 kN/m³. The
[Slide2 verification manual](https://static.rocscience.cloud/assets/verification-and-theory/Slide2/Slide_SlopeStabilityVerification.pdf)
gives a referee value of 1.00, and Bishop's method is reported to give 0.987. The first preset is
that slope.

## Exercises

1. For $\varphi = 30°$, what are $K_a$ and $1/K_a$? By what factor can sideways stress vary?
2. Why are thrust faults flatter than normal faults?
3. Find the steepest dry, cohesionless slope that stands. What is it called?
4. For the cutting, how much water brings $F$ down to 0.8?
