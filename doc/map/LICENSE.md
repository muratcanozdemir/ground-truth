# Map data

These files are not covered by the licences of the rest of the book. `scripts/maps.py` makes them.

- `land.json`: from [Natural Earth](https://www.naturalearthdata.com/), public domain.
- `faults.json`: from the [GEM Global Active Faults Database](https://github.com/GEMScienceTools/gem-global-active-faults)
  (Styron and Pagani, 2020), clipped and simplified, under
  [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). This file is shared under the same licence.
- `quakes.json`: from the [USGS earthquake catalogue](https://earthquake.usgs.gov/), public domain.
- `gps.json`: station velocities from the [Nevada Geodetic Laboratory](https://geodesy.unr.edu/), with Europe held
  still, cut by `scripts/gps.py`. Cite Blewitt, Kreemer, Hammond and Gazeaux (2016),
  [doi:10.1002/2015JB012552](https://doi.org/10.1002/2015JB012552).
- `california-`, `himalaya-`, `japan-` and `oklahoma-*.json`: the same three sources and licences, for
  those regions.
