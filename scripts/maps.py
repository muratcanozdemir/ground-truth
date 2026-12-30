#!/usr/bin/env python3
"""Cuts open map data down to Turkey and the Aegean, or another region, for doc/demo/map.js.

Takes a directory holding three downloads, and writes doc/map/*.json:
  land.geojson    Natural Earth 1:10m land (public domain)
  faults.geojson  GEM Global Active Faults, harmonized (CC BY-SA 4.0)
  quakes.geojson  USGS ComCat, magnitude 6 and over in the region (public domain)
https://github.com/nvkelso/natural-earth-vector/blob/master/geojson/ne_10m_land.geojson
https://github.com/GEMScienceTools/gem-global-active-faults
https://earthquake.usgs.gov/fdsnws/event/1/
"""

import datetime
import json
import pathlib
import sys

WEST, SOUTH, EAST, NORTH = 19.0, 32.5, 45.0, 43.0


def simplify(line, tolerance):
    """Douglas and Peucker's: keep the points that stray from the chord."""
    if len(line) < 3:
        return line
    (ax, ay), (bx, by) = line[0], line[-1]
    dx, dy = bx - ax, by - ay
    length = (dx * dx + dy * dy) ** 0.5
    far, worst = 0, -1.0
    for i in range(1, len(line) - 1):
        x, y = line[i]
        miss = abs(dx * (y - ay) - dy * (x - ax)) / length if length else ((x - ax) ** 2 + (y - ay) ** 2) ** 0.5
        if miss > worst:
            far, worst = i, miss
    if worst <= tolerance:
        return [line[0], line[-1]]
    return simplify(line[: far + 1], tolerance)[:-1] + simplify(line[far:], tolerance)


def clip(ring):
    """Sutherland and Hodgman's: a ring cut to the box, one side at a time."""
    for axis, bound, sign in ((0, WEST, 1), (0, EAST, -1), (1, SOUTH, 1), (1, NORTH, -1)):
        out = []
        for i, b in enumerate(ring):
            a = ring[i - 1]
            inside_a, inside_b = sign * (a[axis] - bound) >= 0, sign * (b[axis] - bound) >= 0
            if inside_a != inside_b:
                t = (bound - a[axis]) / (b[axis] - a[axis])
                out.append([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])])
            if inside_b:
                out.append(b)
        ring = out
        if not ring:
            break
    return ring


def rounded(line):
    return [[round(x, 3), round(y, 3)] for x, y in line]


def within(point):
    return WEST <= point[0] <= EAST and SOUTH <= point[1] <= NORTH


def main(source, prefix=""):
    source, out = pathlib.Path(source), pathlib.Path(__file__).resolve().parent.parent / "doc" / "map"
    load = lambda name: json.loads((source / name).read_text())["features"]
    write = lambda name, data: (out / (prefix + name)).write_text(json.dumps(data, separators=(",", ":"), ensure_ascii=False) + "\n")

    land = []
    for feature in load("land.geojson"):
        shape = feature["geometry"]
        polygons = shape["coordinates"] if shape["type"] == "MultiPolygon" else [shape["coordinates"]]
        for polygon in polygons:
            for ring in polygon:
                cut = clip([p[:2] for p in ring])
                if len(cut) < 4:
                    continue
                # A closed ring's ends coincide: simplify it in two halves.
                half = len(cut) // 2
                thin = simplify(cut[: half + 1], 0.012)[:-1] + simplify(cut[half:], 0.012)
                if len(thin) >= 4:
                    land.append(rounded(thin))
    write("land.json", land)

    faults = []
    for feature in load("faults.geojson"):
        shape, about = feature["geometry"], feature["properties"]
        lines = shape["coordinates"] if shape["type"] == "MultiLineString" else [shape["coordinates"]]
        for line in lines:
            if any(within(p) for p in line):
                faults.append([about.get("name") or "", about.get("slip_type") or "", rounded(simplify([p[:2] for p in line], 0.01))])
    write("faults.json", faults)

    quakes = []
    for feature in load("quakes.geojson"):
        about = feature["properties"]
        lon, lat = feature["geometry"]["coordinates"][:2]
        when = datetime.datetime(1970, 1, 1) + datetime.timedelta(milliseconds=about["time"])
        if within((lon, lat)):
            quakes.append([when.date().isoformat(), round(about["mag"], 1), round(lon, 2), round(lat, 2)])
    write("quakes.json", quakes)
    print(f"{len(land)} rings, {len(faults)} fault traces, {len(quakes)} earthquakes")


if __name__ == "__main__":
    # Another part of the world: maps.py <downloads> <name> <west> <south> <east> <north>
    if len(sys.argv) > 2:
        WEST, SOUTH, EAST, NORTH = map(float, sys.argv[3:7])
        main(sys.argv[1], sys.argv[2] + "-")
    else:
        main(sys.argv[1])
