"""LLP 0049.017.014. Bind each full O5 scanner to both frozen VM call sites."""
import json
import os
from pathlib import Path
import subprocess as sp
import sys
from tempfile import TemporaryDirectory

import routes
from chunks import check_pins, words
from cuts import HERE, audit, audit_probe

if not __debug__:
    raise RuntimeError("Assertions are required")

CORE = ("Reach.separate", "Locate.position", "Sweep.cost", "Sweep.advance", "Sweep.last",
        "RunWide.result", "Passage.connect", "Bridge.resume", "Bridge.complete", "Exercise.ordered")


def body(tag, leaf):
    code = words(tag, leaf)
    p = "scanner_" + tag
    lines = [f"def {p} : ByteLeaf.Text := ⟨{code[0][0]},{code}⟩"]
    for module in ("Segments", "Quad", "ShortCode"):
        name = module + "_" + tag
        lines.append(f"theorem {name} : {module}.Linked {p} := by")
        lines.append("  constructor <;> intro m s b n <;> rfl")
        lines.append(f"#print axioms {name}")
    lines += [f"theorem verified_{tag} : RunWide.Verified {p} :=",
              f"  RunWide.verify Segments_{tag} Quad_{tag} ShortCode_{tag}",
              f"#print axioms verified_{tag}"]
    return "\n".join(lines)


def client(key, leaf, windows):
    lines = []
    assert len(windows) == len(leaf["bl"]) == 2
    for j, (start, bl, full, short, bad, cursor) in enumerate(routes.SITES):
        assert hex(bl) == leaf["bl"][j]
        pc = [*range(start, full, 4), *range(short, short + 24, 4)]
        ops = [int(w, 16) for w in windows[j]]
        assert len(pc) == len(ops) == 13
        code = list(zip(pc, ops))
        tag = f"{key}_{j}"
        site = f"site_{tag}"
        n, a, index, byte = (22, 23, 8, 9) if j == 0 else (25, 24, 9, 8)
        ascii_pc, high = routes.EXITS[j]
        lines += [
            f"def {site} : Passage.Site := ⟨{start},{cursor},{n},{a},{full},{index},{byte},{ascii_pc},{high},{bad},{code}⟩",
            f"theorem client_{tag} : Passage.Linked {site} scanner_{key} (Passage.run {site}) := by",
            "  constructor", "  · intro m call s; rfl", "  · intro m call s l; rfl",
            "  · intro m call s l; rfl",
            "  · decide +kernel", "  · decide +kernel", "  · decide +kernel",
            f"#print axioms client_{tag}",
            f"theorem composed_{tag} : Passage.Meets {site} scanner_{key} (Passage.run {site}) :=",
            f"  Passage.connect client_{tag} verified_{key}",
            f"#print axioms composed_{tag}",
            f"theorem conditional_{tag} : Bridge.Correct {site} scanner_{key} (Passage.run {site}) :=",
            f"  Bridge.complete composed_{tag}",
            f"#print axioms conditional_{tag}",
        ]
    return "\n".join(lines)


def tests(key, leaf):
    p = "scanner_" + key
    checks = [f"grid {p}", f"multi {p}", f"denied {p}", f"border {p}",
              f"single {p} 4096 4095 92", f"single {p} 4096 4096 34"]
    for j in range(2):
        checks.extend([f"agree site_{key}_{j} {p}", f"refused site_{key}_{j} {p}",
                       f"destinations site_{key}_{j} {p}", f"huge site_{key}_{j} {p}",
                       f"unlicensed site_{key}_{j}", f"controlIndex site_{key}_{j}",
                       f"signTest site_{key}_{j} {p}"])
    # Wrong successful executions and refused executions must be distinct.
    # In-memory changes to model input only. Never produce altered executables.
    code = words(key, leaf)
    # Each of FMOV W and CBNZ W alone discards the spurious high lanes.
    # Only widening both lets the zero-filled half force an early exit.
    moved = f"(ChunkChecks.change {p} 95 0x9e660023)"
    wide = f"(ChunkChecks.change {moved} 96 0xb5fffd43)"
    checks += [f"single {moved} 15 14 34",
               f"single (ChunkChecks.change {p} 96 0xb5fffd43) 15 14 34",
               f"runs {wide} 15 14 34 && !single {wide} 15 14 34"]
    wrong = [(29, 0xad400c02, 80, 48, 34), (52, 0x4ea41c86, 80, 79, 34),
             (64, 0x54000103, 7, 2, 128), (77, 0x8b430c00, 32, 13, 92),
             (83, 0xd1004021, 80, 51, 255),
             (25, 0xd1003c00, 17, 16, 34), (59, 0x54fffc23, 80, 80, 34),
             (28, 0xad400000, 80, 16, 128)]
    for j, w, n, i, b in wrong:
        assert w != code[j][1]
        args = f"(ChunkChecks.change {p} {j} {w}) {n} {i} {b}"
        if j in (25, 59, 28):
            checks.append(f"!runs {args}")
        else:
            checks.append(f"runs {args} && !single {args}")
    return "\n".join("#guard " + expr for expr in checks)


def script(meta, windows):
    lines = ["import Exercise", "open Exercise",
             "set_option maxRecDepth 12000", "set_option maxHeartbeats 2400000"]
    lines.extend("#print axioms " + name for name in CORE)
    for key in ("delegate_a", "delegate_b"):
        leaf = meta[key]["leaf"]
        check_pins(key, leaf)
        lines.extend([body(key, leaf), client(key, leaf, windows[key]), tests(key, leaf)])
    return "\n".join(lines) + "\n"


def verify(source):
    with TemporaryDirectory() as tmp:
        env = dict(os.environ, LEAN_PATH=tmp)

        def lean(*args):
            return sp.check_output(["lean", "-j2", "-M1500", "-DwarningAsError=true", *args],
                                   cwd=HERE, env=env, text=True, stderr=sp.STDOUT)
        try:
            for name in ("Return Route Transport Journal Use Prefix ByteView ByteLeaf LoopBody ScanLaw "
                         "RunScan Wide Masks Chunks Window Glide Traverse Digits Limits ChunkChecks "
                         "Reach Locate Sweep Stream Segments Narrow Quad FoldMask FourLoads Ordered "
                         "Stages LowMask ShortCode Eight Tiny RunWide Passage Bridge Exercise").split():
                lean("-o", Path(tmp)/(name+".olean"), name+".lean")
            path = Path(tmp)/"Schedules.lean"
            audit_probe(lean, path)
            assert source.count("\n#guard ") == 62
            path.write_text(source)
            audit(lean(path), len(CORE) + 20)
        except sp.CalledProcessError as e:
            print("\n".join(s for s in e.output.splitlines() if "depends on" not in s)[:1800])
            raise SystemExit(1)


if __name__ == "__main__":
    if len(sys.argv) > 2:
        raise SystemExit("usage: python3 -B schedules.py [frozen-build-directory]")
    meta = json.loads((HERE/"results/build.json").read_text())
    records = json.loads((HERE/"results/routes.json").read_text())
    mode = "pinned fixture replay"
    if len(sys.argv) == 2:
        fresh = routes.extract(Path(sys.argv[1]).resolve(), meta)
        assert json.loads(json.dumps(fresh)) == records
        mode = "extracted images"
    routes.controls(meta, records)
    verify(script(meta, routes.validate(meta, records)))
    print(mode, "two whole scanners, four caller slices, 30 axiom audits and 62 guards")
