"""Keep both call graphs at the same addresses when implementations trade places."""
# @ref LLP 0049.017.011#replacing-the-reader
import json
import re
import subprocess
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


# @ref LLP 0049.017.011#replacing-the-writer
# @ref LLP 0049.017.011#carrying-the-cache-through-every-edge
def pad(source, name, words, extra):
    start = source.index("_elm_"+name+":\n")
    stop = source.find(".p2align", start)
    if stop == -1:
        stop = len(source)
    require(source[start:stop].count(".long ") == len(words), name+" slot")
    return source[:stop] + f".fill {extra},4,0xd503201f\n" + source[stop:]


def place(old, new):
    orig, actual = (procedures(d/"plan.json") for d in (old, new))
    source, candidate = ((d/"program.S").read_text() for d in (old, new))
    for name in orig:
        if name not in changed:
            require(orig[name] == actual[name], name + " changed")
            continue
        before, after = orig[name]["words"], actual[name]["words"]
        extra = len(after) - len(before)
        if experiment in ("early", "layout"):
            require(extra == 0, name + " length")
        if extra == 0:
            require(after != before, name + " schedule")
            require(dict(orig[name], words=after) == actual[name], name + " metadata")
        elif extra > 0:
            source = pad(source, name, before, extra)
        else:
            candidate = pad(candidate, name, after, -extra)
    # Preserve both unpadded inputs so a later trial can reuse either.
    (new/"candidate.S").write_text(candidate)
    (new/"previous.S").write_text(source.replace("_elm_", "_base_"))


# @ref LLP 0049.017.011#carrying-state-through-blocks
def controls(folder):
    names = ["_gold_feed", "_gold_fare", "_matched_feed", "_matched_settle",
             "_four_feed", "_four_settle", "_retained_feed", "_retained_settle",
             "_gale_feed", "_tuned_settle"]
    if experiment == "early":
        names = names[:4] + names[-2:] + ["_gale_fare"]
    listing = subprocess.check_output(
        ["llvm-objdump", "-d", "--disassemble-symbols=" + ",".join(names), folder / "joint"],
        text=True)
    found = re.findall(r"^([0-9a-f]+) <(_\w+)>:$", listing, re.M)
    require(sorted(name for _, name in found) == sorted(names), "missing comparison symbol")
    words = re.findall(r"^([0-9a-f]+):\s+([0-9a-f]{8})\s", listing, re.M)
    addresses = {int(pc, 16) for pc, _ in words}
    require(all(int(pc, 16) in addresses for pc, _ in found), "empty control")
    return found, words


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
            if name not in changed:
                require(a[name]["words"] == b[name]["words"], name)
        print(route, "unchanged words outside", *changed, "at",
              *(hex(a[name]["address"]) for name in changed))
    for name in changed:
        require(first[name]["address"] != other[name]["address"], name+" did not move")
        for a, b in [(first, other), (control, swapped)]:
            require(a[name]["words"] == b[name]["words"], name+" changed across positions")


experiment = sys.argv.pop(1)
changed = {"layout": ("refill",), "early": ("fare",), "vector": ("fare",), "batch": ("feed", "refill"),
           "reopen": ("feed", "refill"), "wide": ("feed", "refill"), "step": ("feed", "refill")}[experiment]
if len(sys.argv) == 3:
    place(Path(sys.argv[1]), Path(sys.argv[2]))
else:
    if experiment in ("wide", "step"):
        folders = [Path(sys.argv[1])/p/r for p in ("front", "back") for r in ("x6", "x7")]
        fixed = controls(folders[0])
        for folder in folders[1:]:
            require(fixed == controls(folder), "comparison functions moved or changed")
        print("same ten comparator listings and addresses across all four images",
              len(fixed[1]), "words")
    for r in ("x6", "x7"):
        if experiment in ("early", "reopen", "layout"):
            a, b = (controls(Path(sys.argv[1])/p/r) for p in ("front", "back"))
            require(a == b, "comparison functions moved or changed")
            print(r, len(a[0]), "fixed comparison listings across positions", len(a[1]), "words")
        check(Path(sys.argv[1]), r)
