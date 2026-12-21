"""Instantiate Ultra's proof at the sites in a single linked K client."""
# @ref LLP 0049.017.014#chunk-contracts
from dataclasses import dataclass
from hashlib import sha256
from pathlib import Path
import re
import subprocess as sp

BASE = 0x100000000
SWEEP = 0x3d798
LIVE = 0x3da68
END = 0x3e114
PRODUCE = 0x70f4
PUBLISH = 0x68ec


def addresses(asm):
    def symbol(name):
        [value] = re.findall(rf"^([0-9a-f]+) <_u_{name}>:$", asm, re.M)
        return int(value, 16) - BASE

    def call(name):
        [value] = re.findall(rf"^([0-9a-f]+): .*?\bbl\s+.*?<_u_{name}>$", asm, re.M)
        return int(value, 16) - BASE

    sweep, live, end = map(symbol, ("sweep", "live", "settle"))
    publish, produce = map(call, ("settle", "live"))
    if not (0 < publish < publish+0x6c < produce < produce+8 < sweep):
        raise ValueError("unexpected order or overlapping sites")
    if any(pc % 4 for pc in (publish, produce, sweep)):
        raise ValueError("unaligned site")
    if live-sweep != LIVE-SWEEP or end-live != END-LIVE:
        raise ValueError("changed producer layout")
    return sweep, publish, produce


def controls(asm, sweep, publish, produce):
    def symbol(address):
        return f"{BASE+address:x}"

    def moved(address, delta):
        return asm.replace(symbol(address), symbol(address+delta))

    for damaged in (asm.replace("<_u_live>:", "<_absent>:"), asm+asm,
                    moved(sweep, 4), moved(publish, 1), moved(produce, publish-produce+4)):
        try:
            addresses(damaged)
        except ValueError:
            continue
        raise AssertionError("unexpected producer site accepted")


def once(s, old, new):
    if s.count(old) != 1:
        raise ValueError("unexpected Ultra source at "+old[:48])
    return s.replace(old, new)


@dataclass(frozen=True)
class Region:
    first: int
    last: int
    new: int


# Locations in this *pinned* proof include both literal PCs and names
# of generated Lean blocks. Freeze file, offset and spelling for each
# edited token, including all references into the caller continuations.
SITES = "390c69af24d9511565eacd81f83102683065b8b02ee47e36b3db606008bf676e"
TOKEN = re.compile(r"\b(0x|b_|step_|sound_)([0-9a-f]+)\b")


def translate(sources, layout, expected=SITES):
    trace = sha256()

    def replace(match):
        prefix, digits = match.groups()
        pc = int(digits, 16)
        for r in layout:
            if r.first <= pc <= r.last:
                if (pc-r.first) % 4:
                    raise ValueError("unaligned instruction")
                trace.update(f"{name}:{match.start()}:{match.group()}\n".encode())
                return prefix + f"{r.new+pc-r.first:x}"
        return match.group()

    result = {}
    for name, src in sorted(sources.items()):
        result[name] = TOKEN.sub(replace, src)
    if trace.hexdigest() != expected:
        raise ValueError("unrecognized relocation sites "+trace.hexdigest())
    return result


def proofs(folder):
    files = [*folder.glob("*.lean"), folder/"BadReturn.lean.in", folder/"shift.py", folder/"bind.py"]
    sources = {f.name: f.read_text() for f in files}
    # The K driver contains only the commit-first caller.
    _, tail = sources["Calls.lean"].split("private theorem value")
    src = Path(__file__).with_name("Publish.lean.in").read_text()+"\nprivate theorem value"+tail
    src = once(src, "intro batch s args", "intro s args")
    sources["Calls.lean"] = once(src, "exact paths s batch", "exact paths s")
    sources["bind.py"] = once(sources["bind.py"], "(0x2c1c, 0x2c34), ", "")
    return sources


def layout(sweep, publish, produce):
    return (Region(SWEEP, END, sweep), Region(PRODUCE, PRODUCE+8, produce),
            Region(PUBLISH, PUBLISH+0x6c, publish))


def instantiate(folder, image):
    # Only in a private git archive. The binder checks the words against
    # the executable and regenerates the transfer and instruction proofs.
    asm = sp.check_output(["xcrun", "llvm-objdump", "-d", image], text=True)
    sweep, publish, produce = addresses(asm)
    controls(asm, sweep, publish, produce)
    print("combined image", hex(sweep), hex(publish), hex(produce))
    sources = proofs(folder)
    sites = layout(sweep, publish, produce)
    changed = translate(sources, sites)
    moved = translate({**sources, "probe": "0x10000 0x100000"}, layout(0x100000, 0x11000, 0x12000))
    assert moved["probe"] == "0x10000 0x100000"
    assert "SWEEP = 0x100000" in moved["bind.py"]
    assert "step_10097c " in moved["Calls.lean"]
    wrong = sources["Calls.lean"].replace("0x692c", "0x6930", 1)
    for mutation in ({"probe": "0x3d798"}, {"Calls.lean": wrong}):
        try:
            translate({**sources, **mutation}, sites)
        except ValueError:
            continue
        raise AssertionError("changed relocation accepted")
    binder = once(changed["bind.py"], '["100002c1c", "1000068ec"]', f'["{BASE+publish:x}"]')
    changed["bind.py"] = once(binder, '["1000070f4"]', f'["{BASE+produce:x}"]')
    for name, text in changed.items():
        if text != (folder/name).read_text():
            (folder/name).write_text(text)
    return produce, publish
