# Slow flow

A long concrete bridge sags a little more every year under the same weight. Scandinavia is still
rising, thousands of years after its ice melted. And the rock of the mantle, solid enough to carry
earthquake waves, turns over like a pan of soup.

<link rel="stylesheet" href="demo/demo.css">
<script type="module" src="demo/flow.js"></script>

## Creep

Put a load on, leave it, take it off.

<div class="demo creep-demo">
<p>
<button type="button" data-scene="concrete" aria-pressed="true">A concrete column</button>
<button type="button" data-scene="mantle" aria-pressed="false">The mantle</button>
</p>
<canvas class="creep" role="img" aria-label="Strain against time"></canvas>
<dl class="numbers"></dl>
<p>
<label>Hold the load for <input type="range" data-name="off" min="0.02" max="1" step="0.02" value="0.5"> <output></output></label>
</p>
</div>

There are three answers at once. A **spring** stretches immediately and returns. A **delayed**
part creeps in and creeps back. A part that **flows** never returns. The simplest model with all
three, a **Burgers body**, is two springs and two dashpots:

$$\varepsilon(t) = \frac{\sigma}{E}\left[1 + \frac{t}{\tau_M} + \beta\left(1 - e^{-t/\tau_K}\right)\right]$$

The **Maxwell time** $\tau_M = \eta/E$, viscosity over stiffness, is when the flow has added as much
as the spring. Compare it with how long you watch: that ratio is the **Deborah number**. Watch for
much less than $\tau_M$ and you see a solid; much more, a liquid. For the mantle $\tau_M$ is a few
centuries: it rings like a solid for an earthquake and flows like a fluid over an ice age.

```rust,ignore
{{#include ../crates/mech/src/creep.rs:strain}}
```

## Convection

Heat rock from below and it expands, becomes buoyant, and wants to rise. Viscosity holds it back,
and conduction drains the heat away before it gets far. One number says who wins, the
**Rayleigh number**

$$Ra = \frac{\rho g \alpha\,\Delta T H^3}{\eta \kappa}$$

with $\alpha$ the thermal expansion, $\Delta T$ the temperature difference, $H$ the depth and
$\kappa$ the thermal diffusivity. The cube of the depth is why size matters: a thimble of
syrup warmed from below only conducts, while the mantle, 2900 km deep, has $Ra$ of the order of
ten million or more despite a viscosity near $10^{21}$ Pa·s.

<div class="demo convect-demo">
<canvas class="convect" role="img" aria-label="Temperature and flow in a box heated from below"></canvas>
<dl class="numbers"></dl>
<p>
<button type="button" class="run">Pause</button>
<button type="button" class="finish">Skip to steady</button>
<label>Rayleigh number (logarithmic) <input type="range" data-name="rayleigh" min="2.6" max="5" step="0.1" value="4"> <output></output></label>
</p>
</div>

1. **Set $Ra$ near 500.** The roll dies, and heat only conducts: $Nu = 1$.
2. **Raise it.** Past a threshold the fluid turns over, and carries more heat than conduction.
3. **At 100,000,** hot and cold collect into thin layers and narrow plumes.

### The equations

Flow this slow has no inertia: at every instant buoyancy balances viscosity (**Stokes flow**). In
two dimensions a streamfunction $\psi$ satisfies both that and mass conservation, and the
temperature is carried and conducted:

$$\nabla^4\psi = Ra\,\frac{\partial T}{\partial x}, \qquad
\frac{\partial T}{\partial t} + \mathbf v\cdot\nabla T = \nabla^2 T$$

Because the flow has no memory, it is found afresh at every step, directly:

```rust,ignore
{{#include ../crates/mech/src/convect.rs:stokes}}
```

## What the model leaves out

- **Viscosity that depends on temperature and stress.** Mantle rock's viscosity changes by many
  powers of ten with temperature, which makes a stiff lid on top (the plates), and it flows by a
  power law of stress, which this solver cannot do.
- **Plates.** Nothing here breaks, so there is no plate tectonics.
- **Spherical shape, internal heating, three dimensions,** and changes of mineral with depth.
- **Concrete** creep depends on age at loading, humidity and temperature, and design codes use
  fitted curves, not two springs. The numbers here are illustrative.

## Checks

The convection solver is compared with case 1a of the benchmark of Blankenbach and others (1989):
at $Ra = 10^4$, $Nu = 4.884409$ and an rms speed of $42.864947$. It is within 0.5 % and 1 % on a
grid of 48 cells each way. Higher Rayleigh numbers are less accurate. The creep formula is
compared with its springs and dashpots stepped through time.

## Exercises

1. Glass in old windows is said to have flowed. A
   [study of a medieval glass like Westminster Abbey's](https://doi.org/10.1111/jace.15092) puts its
   viscosity at room temperature near $10^{24}$ Pa·s or more. With a stiffness of 70 GPa, what is its Maxwell
   time? Compare that with the age of a cathedral.
2. Why does doubling the depth of a layer raise $Ra$ eightfold?
3. Estimate the mantle's $Ra$ with $\rho = 4000$ kg/m³, $\alpha = 2\times10^{-5}$ K⁻¹,
   $\Delta T = 3000$ K and $\kappa = 10^{-6}$ m²/s.
