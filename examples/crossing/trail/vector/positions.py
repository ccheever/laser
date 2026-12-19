"""Keep both call graphs at the same addresses when the two readers trade places."""
# @ref LLP 0049.017.011#replacing-the-reader
import json
from pathlib import Path
import sys


def require(test, what):
    if not test:
        raise ValueError(what)


def procedures(path):
    obj = json.loads(path.read_bytes())
    require(obj["proved"] is False and obj["selectable"] is False, "inspection only")
    result = {p["symbol"].split("_", 2)[-1]: p for p in obj["procedures"]}
    require(set(result) == {"charge", "revisit", "refill", "feed", "fare", "settle"}, path)
    return result


def place(old, new):
    orig, actual = (procedures(d/"plan.json") for d in (old, new))
    for name in orig:
        if name != "fare":
            require(orig[name] == actual[name], name + " changed")
    extra = len(actual["fare"]["words"]) - len(orig["fare"]["words"])
    require(extra > 0, "expected longer reader")
    source = (old/"program.S").read_text()
    start = source.index("_elm_fare:\n")
    stop = source.index(".p2align", start)
    require(source[start:stop].count(".long ") == len(orig["fare"]["words"]), "reader slot")
    padded = source[:stop] + f".fill {extra},4,0xd503201f\n" + source[stop:]
    (new/"previous.S").write_text(padded.replace("_elm_", "_base_"))


def check(root, route):
    def paths(position):
        folder = root/position/route
        reports = [folder/name for name in ("linked.json", "previous.json")]
        entries = [json.loads(p.read_bytes()) for p in reports]
        for key in ("image_blake3", "graph_blake3", "source_blake3"):
            require(entries[0][key] and entries[0][key] == entries[1][key], key)
        return [procedures(p) for p in reports]

    first, control = paths("front")
    other, swapped = paths("back")
    for a, b in [(first, swapped), (control, other)]:
        for name in a:
            for key in ("address", "file_offset", "alignment"):
                require(a[name][key] == b[name][key], (route, key, name))
            if name != "fare":
                require(a[name]["words"] == b[name]["words"], name)
        print(route, "identical caller and writer words at the same addresses, reader at",
              hex(a["fare"]["address"]))
    require(first["fare"]["address"] != other["fare"]["address"], "reader did not move")
    for a, b in [(first, other), (control, swapped)]:
        require(a["fare"]["words"] == b["fare"]["words"], "reader changed across positions")


if len(sys.argv) == 3:
    place(Path(sys.argv[1]), Path(sys.argv[2]))
else:
    for r in ("x6", "x7"):
        check(Path(sys.argv[1]), r)
