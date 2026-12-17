"""Build after extent.py. Same live sets, one K call per original vector."""
import json
import os
from pathlib import Path
import sys

from extent import HERE, ARMS, TRIALS, inspect, study, summary


def build(w, pin=None):
    old = w/"old"
    old.mkdir()
    for dest, source in ((old, study.HERE), (w, HERE.parent/"reference/empty")):
        (dest/"words.lsrk").write_bytes((source/"words.lsrk").read_bytes())
        (dest/"read.lsrk").write_bytes((source/"read.lsrk").read_bytes()+(HERE/"tally.lsrk").read_bytes())
    return select(w, "whole", pin)


def select(w, arm, pin):
    flags = ["--release", "--json", "--symbol-prefix", arm+"_", "--prove-asm", "--asm-only",
             "words.joined", "--codegen-group", "read,words", "--value-result",
             "read.tally,read.cleared,words.empty", "--value-calls", "--require-loop-words",
             "read.value_tally=words.joined", "--fixed-view", "read.cleared=4", "--model-reference",
             "old/read.lsrk", "--emit-caller", "read.cleared,ref.read.cleared,read.tally,ref.read.tally",
             "--require-model-eq", "read.cleared=ref.read.cleared,read.tally=ref.read.tally",
             "--emit-abi", arm, "--static-lib", arm+"/lib.a"]
    if pin:
        flags += ["--require-model-reference-id", pin]
    receipt = json.loads(study.command([os.environ["LASER"], "build", "read.lsrk", *flags], w))
    print(receipt["caller_model"]["reference"]["id"], receipt["native"]["loop_words"])
    return receipt


def prove(w, arm="whole"):
    check = w/("Full.lean" if arm == "whole" else arm+".lean")
    sources = [w/arm/"caller.lean", HERE.parent/"reference/empty/Emitter.lean",
               HERE/"Consume.lean", HERE/"Tally.lean"]
    check.write_bytes(b"".join(p.read_bytes() for p in sources))
    proof = study.command(["lean", "-DwarningAsError=true", check], HERE.parents[3]/"lean/LaserCheck")
    assert "Ibex.tally" in proof and "sorryAx" not in proof
    print(proof.splitlines()[-1])


def link(w, extra=False, tuned=False, regroup=False):
    base = w.parent
    archives = ["whole" if a == "portable" else a for a in ARMS]
    if extra:
        archives[archives.index("lone")] = "free"
        study.command([os.environ["LASER"], "build", "read.lsrk", "--release", "--json",
            "--symbol-prefix", "free_", "--portable-blocks", "--codegen-group", "read,words",
            "--value-result", "read.tally,read.cleared,words.empty", "--value-calls",
            "--require-object-leaf", "read.value_tally", "--emit-abi", "free", "--static-lib", "free/lib.a"], w)
        study.command(study.FLAGS + ["--crate-type=lib", "--emit=obj", HERE/"flat.rs", "-o", "flat.o"], w)
        (w/"flat_binding.rs").write_text((w/"whole/read.rs").read_text().replace("whole_", "flat_"))
    if regroup:
        assert extra and tuned
        archives[archives.index("slow")] = "simd"
        archives[archives.index("repeat")] = "reduced"
    for a in archives:
        if a not in ("whole", "free", "simd", "reduced"):
            (w/a).symlink_to(base/a, target_is_directory=True)
    (w/"pairs.rs").write_bytes((study.BYTECODE/"pairs.rs").read_bytes())
    old = (study.HERE/"driver.rs").read_text()
    trial = (HERE/"vectors.rs").read_text()
    trial = trial.replace("// INSERT PAIRED TIMER", old[old.index("fn run("):old.index("fn batch(")])
    trial = trial.replace("// INSERT MAIN", old[old.index("fn main("):])
    (w/"driver.rs").write_text(trial)
    libs = study.engine(Path(os.environ["IBEX3"]).resolve())
    flags = study.FLAGS + ["-Clto=fat", "-L", f"dependency={libs['ibex_bc'].parent}",
                "--extern", "ibex_bc="+str(libs["ibex_bc"]), "--extern", "ibex_aot="+str(libs["ibex_aot"]),
                "--extern", "layout="+str(base/"liblayout.rlib")]
    if extra:
        flags += ["--cfg", 'feature="extra"', "-C", "link-arg=flat.o"]
    if tuned:
        (w/"neon.rs").write_bytes((HERE/"neon.rs").read_bytes())
        flags += ["--cfg", 'feature="tuned"']
    if regroup:
        flags += ["--cfg", 'feature="regroup"']
    exe = study.link(w, flags+["--cfg", 'feature="memory"'], archives, "memory")
    study.command([exe, "check"], w)
    (w/"memory.txt").write_text(study.command([exe, "0", *apps(w)], w))
    study.link(w, flags+["-Clinker="+str(study.HERE/"relink.py")], archives, "order0")


def apps(w):
    return [w.parent/(n+".ibc") for n in ("mini-react-runtime", "sloppy-react-dashboard")]


def measure(w, extra=False, tuned=False, regroup=False):
    exes = [w/f"order{i}" for i in range(4)]
    _, words = inspect(w, "whole/lib.a", "whole_value_tally")
    positions = set()
    for exe in exes:
        address, linked = inspect(w, exe, "whole_value_tally")
        assert linked == words
        positions.add(address)
        study.command([exe, "check"], w)
    assert len(positions) > 1
    if extra:
        for name, obj in (("free_value_tally", "free/lib.a"), ("flat_value_tally", "flat.o")):
            _, expected = inspect(w, obj, name)
            assert all(inspect(w, exe, name)[1] == expected for exe in exes)
    print("linked", len(words), "words", sorted(positions))
    with (w/"samples.csv").open("x") as out:
        print("link,trial,app,case,arm,ns", file=out)
        for trial in range(48 if regroup else 60 if tuned else TRIALS):
            for j in range(4):
                i = (trial+j) % 4
                rows = study.command([exes[i], str(trial), *apps(w)], w).splitlines()
                assert len(rows) == (24 if regroup else 20 if tuned else 16 if extra else 12)
                for row in rows:
                    print(i, row, sep=",", file=out)
            out.flush()


def results(path, extra=False, tuned=False):
    arms = ['fixed', 'matched', 'paired', 'inline', 'ship']
    if extra:
        arms += ['flat', 'free']
    if tuned:
        arms += ['horizontal', 'across']
    summary.joint.summarize(path, ["app", "case"],
        ["whole/"+c for c in arms] + (["free/flat", "free/ship"] if extra else []) +
        (["free/horizontal", "free/across"] if tuned else []), 60 if tuned else TRIALS, len(arms)+1)


if __name__ == "__main__":
    assert __debug__
    if len(sys.argv) == 1:
        results(HERE/"vectors.csv")
        results(HERE/"controls.csv", True)
        results(HERE/"tuned.csv", True, True)
    else:
        for name in ("vectors", "controls", "tuned"):
            extra, tuned = name != "vectors", name == "tuned"
            w = Path(sys.argv[1]).resolve()/name
            w.mkdir()
            build(w)
            prove(w)
            link(w, extra, tuned)
            measure(w, extra, tuned)
            results(w/"samples.csv", extra, tuned)
