"""LLP 0049.017.014. Lookahead on two linked SIMD schedules and the scalar controls."""
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess as sp
import sys
from tempfile import TemporaryDirectory

from cuts import HERE, audit, audit_probe, extract
from handoff import KEYS, image

if not __debug__:
    raise RuntimeError("Assertions are required")

BOUND = {
    "mixed": (0x10021e600, "64e7ce9816c8ab16b98c1ad6fe4d8e5d37fc04a6b80c68d6cad23d8e10ed7279"),
    "delegate": (0x10021e5c0, "608c91788a5a853ca77781a68dc3dc0d712dbae5859a12a521c7830a709785c6"),
}
CORE = ("Limits.exactly", "Limits.separate", "Route.Transport.run", "Window.cost", "Window.scalar", "Window.window",
        "Masks.clear", "Masks.dispatch", "Traverse.denied", "Glide.step", "Traverse.loop", "Traverse.consequences",
        "Digits.unpack", "Digits.index", "Digits.stopIndex", "ChunkChecks.strict")


def words(key, leaf):
    kind, layout = key.split("_")
    start, digest = BOUND[kind]
    pc = int(leaf["address"], 16)
    assert pc == start + {"a": 0, "b": 28}[layout]
    data = bytes.fromhex(leaf["hex"])
    assert hashlib.sha256(data).hexdigest() == digest
    return [(pc+4*j, w) for j, (w,) in enumerate(struct.iter_unpack("<I", data))]


def vector(key, leaf):
    kind = key.split("_")[0]
    code = words(key, leaf)
    p = "leaf_" + key
    # The read-only graph interpreter runs these changes in memory.
    # No mutated image is written or launched.
    if kind == "mixed":
        changes = [(10,0x4e203601,16,0,128), (11,0x6e328c02,16,15,34),
                   (17,0xb500030b,16,1,92), (19,0x11002108,32,17,0),
                   (21,0x54fffea9,32,29,34), (9,0x3dc00000,32,31,31)]
    else:
        changes = [(9,0x6e203601,16,0,128), (11,0x6e318c00,16,15,92),
                   (16,0xb5000723,16,2,34), (17,0x91002000,32,17,0),
                   (20,0x54000122,80,16,34), (22,0x54fffe62,32,29,92)]
    lines = [f"def {p} : ByteLeaf.Text := ⟨{code[0][0]},{code}⟩"]
    for name in ("Launch","Read","Prepare","Test","Advance"):
        lines.append(f"theorem {name}_{key} : {name} .{kind} {p} := by intro m s b n; rfl")
        lines.append(f"#print axioms {name}_{key}")
    lines += [f"theorem actual_{key} : Digits.Positioned .{kind} {p} :=",
              f"  Digits.supply ⟨Launch_{key},Read_{key},Prepare_{key},Test_{key},Advance_{key}⟩",
              f"#print axioms actual_{key}",
              f"#guard width .{kind} {p}",
              f"#guard shortSecond .{kind} {p}", f"#guard casesFor .{kind} {p}", f"#guard edges .{kind} {p}",
              f"#guard (trial .{kind} {p} 16 0 34 16).isNone",
              f"#guard agrees .{kind} {p} 4096 4095 92"]
    for j, w, n, i, b in changes:
        assert w != code[j][1]
        args = f".{kind} (change {p} {j} {w}) {n} {i} {b}"
        if j in ((17,) if kind == "mixed" else (16,20)):
            lines.append(f"#guard !reaches {args}")
        else:
            lines.append(f"#guard reaches {args} && !agrees {args}")
    return "\n".join(lines)


def control(key, leaf):
    shape = "laser" if key.startswith("k_") else "matched"
    return image(key, leaf) + f"""
theorem licensed_{key} {{m r xs}} (h : ByteLeaf.Grant r (ByteView.read m) xs) :
    ∃ l, Window.Licensed (r 0) xs 0 l ∧ ByteLeaf.Returns r (ScanLaw.packed (Prefix.scan xs)) l
      (leaf_{key}.run m 0 (RunScan.allowance .{shape} xs.length) {{r := r}} []) :=
  Window.scalar worker_{key} h
#print axioms licensed_{key}
"""


def check_pins(key, leaf):
    for altered in (dict(hex=leaf["hex"][:-8]), dict(hex="00000000"+leaf["hex"][8:]),
                    dict(address=hex(int(leaf["address"],16)+4))):
        try:
            words(key, dict(leaf, **altered))
        except AssertionError:
            continue
        raise AssertionError("altered body accepted")


def script(meta):
    lines = ["import Limits", "import ChunkChecks", "open Chunks ChunkChecks",
             "set_option maxHeartbeats 900000", "set_option maxRecDepth 10000"]
    lines.extend("#print axioms " + name for name in CORE)
    for kind in BOUND:
        for layout in "ab":
            key = kind + "_" + layout
            leaf = meta[key]["leaf"]
            check_pins(key, leaf)
            lines.append(vector(key, leaf))
    for layout in "ab":
        lines.append(f"#guard maskGrid leaf_mixed_{layout} leaf_delegate_{layout}")
    for key in KEYS:
        lines.append(control(key, meta[key]["leaf"]))
    return "\n".join(lines)+"\n"


def hardware(lean, folder):
    native = folder/"lanes"
    sp.run(["clang","-std=c11","-O2","-Wall","-Wextra","-Werror",HERE/"lanes.c","-o",native],
           check=True)
    rows = sp.check_output([native],text=True).splitlines()
    assert len(rows) == 16*264*16
    probe = folder/"Hardware.lean"
    probe.write_text("""import ChunkChecks
open Masks
#eval show IO Unit from do
  for i in [:16] do
    for b in [:264] do
      let v := ChunkChecks.pattern i b
      IO.println s!"{(result .mixed v).toNat} {(result .delegate v).toNat}"
""")
    model = lean(probe).splitlines()
    assert len(model) == 16*264
    for i,expected in enumerate(model):
        lane,b = divmod(i,264)
        if b < 256:
            values = [b if j==lane else (b*17+j*23)%256 for j in range(16)]
        else:
            values = [{257:34,263:255}.get(b,65)] * 16
            if 258 <= b <= 262:
                values[lane] = [92,128,0,34,255][b-258]
            if b in (261,262):
                values[(lane+1)%16] = 255 if b == 261 else 34

        def scalar(high):
            return sum(15 << (4*j) for j,v in enumerate(values)
                       if v < 32 or v in (34,92) or (high and v >= 128))
        assert expected == f"{scalar(False)} {scalar(True)}"
        for offset in range(16):
            assert rows[16*i+offset] == expected,(lane,b,offset)
    print("67584 paired masks agree with Arm64 and scalar oracle")


def verify(source, native):
    with TemporaryDirectory() as tmp:
        env = dict(os.environ, LEAN_PATH=tmp)

        def lean(*args):
            return sp.check_output(["lean","-j2","-M1500","-DwarningAsError=true",*args],
                                   cwd=HERE,env=env,text=True,stderr=sp.STDOUT)
        try:
            for name in ("Return","Route","Transport","Journal","Use","Prefix","ByteView",
                         "ByteLeaf","ReplayLeaf","LoopBody","ScanLaw","RunScan","Wide","Masks","Chunks",
                         "Window","Glide","Traverse","Digits","Limits","ChunkChecks"):
                lean("-o",Path(tmp)/(name+".olean"),name+".lean")
            if native:
                hardware(lean, Path(tmp))
            path = Path(tmp)/"Checks.lean"
            audit_probe(lean,path)
            assert source.count("\n#guard ") == 4*(6+6)+2
            path.write_text(source)
            audit(lean(path),len(CORE)+24+16)
        except sp.CalledProcessError as e:
            print("\n".join(s for s in e.output.splitlines() if "depends on" not in s)[:1300])
            raise SystemExit(1)


if __name__ == "__main__":
    if len(sys.argv)>2:
        raise SystemExit("usage: python3 -B chunks.py [frozen-build-directory]")
    meta = json.loads((HERE/"results/build.json").read_text())
    mode = "pinned fixture replay"
    if len(sys.argv)==2:
        root = Path(sys.argv[1]).resolve()
        captures = extract(root, meta)
        assert captures == json.loads((HERE/"results/cuts.json").read_text())
        mode = "extracted images"
    verify(script(meta), len(sys.argv)==2)
    print(mode, "two SIMD schedules and two scalar entries in both layouts")
