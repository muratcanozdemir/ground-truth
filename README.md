# Ground Truth

The mechanics shared by what we build and the Earth, one mechanism at a time, each at two sizes,
with demos that run in the browser. The solvers are written from scratch in Rust.

**Read and play:** <https://muratcanozdemir.github.io/ground-truth/>

## Chapters

| Chapter | Built scale and Earth scale |
|---|---|
| [Bending on a foundation](https://muratcanozdemir.github.io/ground-truth/01-bending.html) | a ground slab on sand, and an ocean plate under a ridge |
| [Waves and resonance](https://muratcanozdemir.github.io/ground-truth/02-waves.html) | a building on soft soil, and a sedimentary basin in an earthquake |
| [Friction and failure](https://muratcanozdemir.github.io/ground-truth/03-failure.html) | a retaining wall and a slope, and the faults of the crust |
| [Stick-slip](https://muratcanozdemir.github.io/ground-truth/04-stick-slip.html) | a squeaking joint, and the earthquake cycle of a fault |
| [Pore water](https://muratcanozdemir.github.io/ground-truth/05-pore-water.html) | a settling clay layer and a dam foundation, and earthquakes set off by injection |
| [Folding](https://muratcanozdemir.github.io/ground-truth/06-folding.html) | the wrinkling skin of a sandwich panel, and folded layers of rock |
| [Wedges](https://muratcanozdemir.github.io/ground-truth/07-wedges.html) | sand pushed in a box, and the thrust belts of mountains |
| [Slow flow](https://muratcanozdemir.github.io/ground-truth/08-slow-flow.html) | creeping concrete, and convection in the mantle |
| [What carries across](https://muratcanozdemir.github.io/ground-truth/09-across-scales.html) | what survives a change of size, and what does not |
| [Where the ground breaks](https://muratcanozdemir.github.io/ground-truth/fault-lines.html) | a map of Turkey and the Aegean, and the places the Fault lines part visits |
| [İsmetpaşa: a fault that creeps](https://muratcanozdemir.github.io/ground-truth/10-ismetpasa.html) | a wall bent by the North Anatolian Fault, and the column of patches behind it |
| [1939 to 1999: the march west](https://muratcanozdemir.github.io/ground-truth/13-march.html) | eight North Anatolian earthquakes, and the stress each passed to the next |
| [The Marmara gap](https://muratcanozdemir.github.io/ground-truth/14-marmara.html) | what the fault south of İstanbul owes, and why a magnitude 6.2 did not pay it |
| [Karlıova and Yedisu: where the faults meet](https://muratcanozdemir.github.io/ground-truth/15-karliova.html) | the corner where Turkey's two great faults meet, and a gap whose history is disputed |
| [6 February 2023: two great earthquakes](https://muratcanozdemir.github.io/ground-truth/16-kahramanmaras.html) | how the East Anatolian rupture outran its own shear waves, and why the second quake is harder to explain |
| [Antakya: the ground under the city](https://muratcanozdemir.github.io/ground-truth/11-antakya.html) | seven instruments in one city in 2023, and what layers of soft ground can explain |
| [The Dead Sea and Cyprus junction](https://muratcanozdemir.github.io/ground-truth/17-dead-sea.html) | two thousand years of written earthquakes around Antakya, and the stretches that have been silent |
| [Elazığ 2020 and the gaps that remain](https://muratcanozdemir.github.io/ground-truth/18-elazig.html) | which stretches of the East Anatolian Fault the 2020 and 2023 earthquakes loaded |
| [All of Anatolia: pushed and pulled](https://muratcanozdemir.github.io/ground-truth/23-anatolia.html) | measured GPS velocities, and which parts of Turkey and the Aegean move as one piece |
| [Crete, 365 and 1303: which fault lifted an island?](https://muratcanozdemir.github.io/ground-truth/19-crete.html) | nine metres of uplift, three candidate faults, and what each would do to the surface |
| [Santorini and Amorgos: magma or fault?](https://muratcanozdemir.github.io/ground-truth/20-santorini.html) | what a dike and a normal fault each do to the surface, and why 2025 was not 1956 |
| [Samos and İzmir: far away, and hit hard](https://muratcanozdemir.github.io/ground-truth/12-izmir.html) | the soft ground under Bayraklı in 2020, and the wave that came ashore at Sığacık |
| [The Gediz and Menderes valleys](https://muratcanozdemir.github.io/ground-truth/21-grabens.html) | how stretching makes western Turkey's long flat valleys, one earthquake at a time |
| [The south-west corner](https://muratcanozdemir.github.io/ground-truth/22-southwest.html) | Burdur, Fethiye, Dinar and Kos: where a sinking sea floor gives way to stretching land |
| [Gediz, Simav, Sındırgı: faults, fluids or both?](https://muratcanozdemir.github.io/ground-truth/24-inland.html) | inland clusters, and how water pressure spreads to distant faults |
| [Van and Central Anatolia](https://muratcanozdemir.github.io/ground-truth/25-van-central.html) | a buried thrust in the east, and slow faults in the middle |
| [The San Andreas Fault](https://muratcanozdemir.github.io/ground-truth/26-san-andreas.html) | California's creeping, broken and silent stretches, beside Turkey's |
| [The Himalaya](https://muratcanozdemir.github.io/ground-truth/27-himalaya.html) | one flat thrust under the whole range, what 2015 moved, and the gap to its west |
| [The Japan Trench, 2011](https://muratcanozdemir.github.io/ground-truth/28-japan.html) | the plate contact that moved tens of metres, and the coast that sank |
| [Earthquakes people set off](https://muratcanozdemir.github.io/ground-truth/29-induced.html) | Oklahoma's wastewater and Groningen's gas |

For understanding, not for design.

## Layout

- `doc/`: the book (mdBook), and the demos' scripts in `doc/demo/`
- `crates/mech`: the solvers; `crates/web`: what the browser calls
- `scripts/`: the build and the checks

## Build

Needs Rust (the toolchain file picks the version), mdBook, mdbook-katex, Node 22 or later and
Google Chrome for the browser check.

```sh
cargo test                        # the solvers, against exact and published solutions
scripts/build.sh                  # the book and the wasm module, into book/
node scripts/test_wasm.mjs        # wasm against native
node scripts/check_demos.mjs      # drives every demo in headless Chrome
node scripts/check_readme.mjs     # the README lists every chapter
python3 -m http.server -d book    # then open http://localhost:8000
```

## Licence

Code: [MIT](LICENSE). Book text: [CC BY 4.0](LICENSE-book). Map data has [its own terms](doc/map/LICENSE.md);
the fault traces are CC BY-SA 4.0.
