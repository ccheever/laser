"""Recheck the K-scheduled scanners in pinned fixtures or fresh private VM images."""
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess as sp
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import routes
import schedules
from cuts import section
from chunks import words

REF = HERE.parent / "results"
BASE = json.loads((REF / "build.json").read_text())
OLD = json.loads((REF / "routes.json").read_text())
PINS = {
    "exact": "608c91788a5a853ca77781a68dc3dc0d712dbae5859a12a521c7830a709785c6",
    "late": "2db59537e8e18524ce6fd0e088877b555cb42388fb99364318a44b567703ce11",
    "serial": "d800653977c69f8e20cb2ce50a1aef13aceb2f5a57f9a14e0fe4d4bce6b5accf",
    "rename": "170bdfa9ed717bbc993a1e05fddca282a061d15eac98e10d25fc27418cfa4883",
    "split": "2f88566c1f9962b8f8b4f5005c220efd0c5b6ee77c345feb6c36c4012b02399d",
}


def size(arm):
    return 456 if arm == "split" else 468


def digest(data):
    return hashlib.sha256(data).hexdigest()


FROZEN = "df85162aa8115fbe081865e8c5944866574616de07c35f4b4b5e7b8010ea74e1"


def frozen():
    raw = (HERE/"results/frozen.json").read_bytes()
    assert digest(raw) == FROZEN
    data = json.loads(raw)
    for path, expected in data["files"].items():
        assert digest((HERE/path).read_bytes()) == expected, path
    return data


def check_record(record, data):
    raw = (json.dumps(record, sort_keys=True, indent=2) + "\n").encode()
    assert digest(raw) == data["files"]["results/build.json"]


def saved():
    data = frozen()
    record = json.loads((HERE/"results/build.json").read_text())
    check_record(record, data)
    # Changing a VM identity and its matching route checksum together must
    # still break the independent record of the measured images.
    other = json.loads(json.dumps(record))
    name = "serial_b"
    site = other["sites"][name]
    site["info"]["image"] = other["images"][name]["sha256"] = "0"*64
    site["checksum"] = routes.checksum(site["info"])
    try:
        check_record(other, data)
    except AssertionError:
        return record
    raise AssertionError("accepted substituted image")


REPEAT = "240e79774f83073b27adede672e89b3cbbb3d16eec004de467f655cb5c5478c7"


def paired_records():
    original = saved()
    other = HERE/"repeat"
    raw = (other/"build.json").read_bytes()
    assert digest(raw + (other/"timings.csv").read_bytes()) == REPEAT
    repeat = json.loads(raw)
    for kind in ("images", "sites"):
        assert repeat[kind].keys() == original[kind].keys()
    for name, image in repeat["images"].items():
        assert image["leaf"] == original["images"][name]["leaf"]
        site = repeat["sites"][name]
        assert site["checksum"] == routes.checksum(site["info"])
        assert site["info"] == dict(original["sites"][name]["info"], image=image["sha256"])
    return original, repeat


def slot(text, arm):
    assert len(text) == 468
    assert text[size(arm):] == struct.pack("<I", 0xd503201f)*((468-size(arm))//4)
    return text[:size(arm)]


def candidate(key, leaf):
    arm, place = key.split("_")
    other = "delegate_" + place
    original = BASE[other]["leaf"]
    old = words(other, original)
    assert leaf["address"] == original["address"] and leaf["bl"] == original["bl"]
    data = bytes.fromhex(leaf["hex"])
    assert digest(data) == PINS[arm] and len(old) == 117 and len(data) == size(arm)
    if arm == "exact":
        assert data.hex() == original["hex"]
    return [(pc, w) for (pc, _), (w,) in zip(old, struct.iter_unpack("<I", data))]


def read_text(exe):
    data = exe.read_bytes()
    addr, size, offset = section(sp.check_output(["otool", "-l", exe], text=True), "__text")
    text = data[offset:offset+size]
    assert size == len(text) and size % 4 == 0
    return addr, text


def read_leaf(exe, arm):
    syms = sp.check_output(["nm", "-n", exe], text=True)
    sym, = re.findall(r"^([0-9a-f]+) T _asm_scan$", syms, re.M)
    pc = int(sym, 16)
    base, text = read_text(exe)
    start = pc - base
    assert 0 <= start <= len(text)-468 and start % 4 == 0
    calls = []
    for i, (w,) in enumerate(struct.iter_unpack("<I", text)):
        if w >> 26 == 0b100101 and base + 4*(i+((w & 0x3ffffff) ^ 0x2000000)-0x2000000) == pc:
            calls.append(hex(base + 4*i))
    return dict(address=hex(pc), bl=calls, hex=slot(text[start:start+468], arm).hex())


def extract(root):
    work = root / "vm"
    meta = {}
    for place in "ab":
        other = "delegate_" + place
        assert digest((work / other).read_bytes()) == BASE[other]["sha256"]
        addr, old = read_text(work / other)
        for arm in PINS:
            key = arm + "_" + place
            exe = work / key
            leaf = read_leaf(exe, arm)
            candidate(key, leaf)
            base, new = read_text(exe)
            start = int(leaf["address"], 16) - base
            assert addr == base and old[:start] == new[:start] and old[start+468:] == new[start+468:]
            meta[key] = dict(leaf=leaf, sha256=digest(exe.read_bytes()))
    sites = routes.extract(root, meta, meta.keys())
    return dict(images=meta, sites=json.loads(json.dumps(sites)))


def verify(record):
    meta, sites = record["images"], record["sites"]
    assert set(meta) == set(sites) == {a + "_" + p for a in PINS for p in "ab"}
    routes.validate(BASE, OLD)
    windows = {}
    for key, entry in sites.items():
        info = entry["info"]
        assert routes.checksum(info) == entry["checksum"]
        pinned = OLD["delegate_" + key[-1]]["info"]
        assert info == dict(pinned, image=meta[key]["sha256"])
        windows[key] = info["windows"]
    start = time.monotonic()
    sources = [schedules.script(meta, {k: v}, candidate, core=i == 0)
               for i, (k, v) in enumerate(windows.items())]
    import witness
    try:
        slot(bytes.fromhex(meta["split_a"]["leaf"]["hex"]) + bytes(12), "split")
    except AssertionError:
        pass
    else:
        raise AssertionError("accepted bad padding")
    schedules.verify(sources, len(meta), lambda folder, lean: witness.exercise(meta, candidate, folder, lean))
    print("10 scanners, 20 caller slices, 113 main + 12 edit axiom audits, 330 guards,",
          round(time.monotonic()-start, 2), "seconds", flush=True)


if __name__ == "__main__":
    record, repeat = paired_records()
    if len(sys.argv) == 2:
        current = extract(Path(sys.argv[1]).resolve())
        assert current in (record, repeat)
        record = current
    elif len(sys.argv) != 1:
        raise SystemExit("usage: python3 -B trial.py [frozen-build-directory]")
    verify(record)
