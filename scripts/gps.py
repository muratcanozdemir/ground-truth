#!/usr/bin/env python3
"""Cuts the Nevada Geodetic Laboratory's GPS velocities down to Turkey and the Aegean, for
doc/demo/blocks.js.

Takes a directory holding two downloads, and writes doc/map/gps.json:
  midas.EU.txt   https://geodesy.unr.edu/velocities/midas.EU.txt  (velocities, Europe held still)
  holdings.txt   https://geodesy.unr.edu/NGLStationPages/DataHoldings.txt  (station places)
Cite Blewitt, Kreemer, Hammond and Gazeaux (2016), doi:10.1002/2015JB012552.
"""

import json
import pathlib
import sys


def main(source):
    source = pathlib.Path(source)
    places = {}
    for line in (source / "holdings.txt").read_text().splitlines()[1:]:
        field = line.split()
        if len(field) > 3:
            places[field[0]] = (float(field[1]), (float(field[2]) + 180) % 360 - 180)
    out = []
    for line in (source / "midas.EU.txt").read_text().splitlines():
        field = line.split()
        if len(field) < 14 or field[0] not in places:
            continue
        lat, lon = places[field[0]]
        if not (34 < lat < 42.5 and 19 < lon < 45):
            continue
        years = float(field[4])
        east, north = (1000 * float(field[i]) for i in (8, 9))
        unsure = max(1000 * float(field[i]) for i in (11, 12))
        # At least three years of record, and known to better than 1 mm a year.
        if years >= 3 and unsure < 1:
            out.append([field[0], round(lon, 3), round(lat, 3), round(east, 2), round(north, 2)])
    target = pathlib.Path(__file__).resolve().parent.parent / "doc" / "map" / "gps.json"
    target.write_text(json.dumps(out, separators=(",", ":")) + "\n")
    print(f"{len(out)} stations")


if __name__ == "__main__":
    main(sys.argv[1])
