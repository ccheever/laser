"""Controlled experiment on the two Ibex3 analyzed liveness streams."""
import json
import os
from pathlib import Path
import re
import shutil
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"batch"))
import study

ORDER = ["carry", "fast", "wide", "scalar", "plain", "lone", "repeat"]


def build(w):
    for f in ("lanes.lsrk", "read.lsrk"):
        shutil.copyfile(HERE/f, w/f)
    for arm in ("carry", "scalar"):
        args = [os.environ["LASER"], "build", "read.lsrk", "--release", "--json",
                "--symbol-prefix", arm+"_", "--emit-abi", arm, "--static-lib", arm+"/lib.a",
                "--codegen-group", "lanes,read", "--value-result", "read.run,lanes.delayed,read.pair,lanes.paired",
                "--value-calls"]
        if arm == "carry":
            args += ["--prove-asm", "--asm-only", "lanes.split,lanes.finish,lanes.mix,lanes.duo,lanes.both",
                     "--require-loop-words", "read.value_pair=lanes.duo@34"]
        else:
            args += ["--portable-blocks"]
        start = time.monotonic()
        data = json.loads(study.command(args, w))
        print(arm, "wall", round(time.monotonic()-start, 3), "proof ms",
              sum(m["proof_ms"] for m in data["modules"]), "edge", data["native"]["value_edges"])


def check_bound(w):
    packet = w/"Carry.lean"
    packet.write_bytes((w/"carry/lanes.selection.lean").read_bytes()+(HERE/"Carry.lean").read_bytes())
    study.command(["lean", packet], HERE.parents[3]/"lean/LaserCheck")


def link(w, args, apps, memory, trial=None):
    # Keep the exact production comparison and timing loop from the
    # extraction experiment, replacing only the arms and edge cases.
    base = (study.HERE/"driver.rs").read_text()
    assert base.count("fn measure(") == base.count("fn main()") == 1
    if trial is None:
        trial = (HERE/"trial.rs").read_text()
    source = base[:base.index("fn measure(")] + trial
    source += base[base.index("fn main()"):].replace("edges();", "check_carry();")
    (w/"driver.rs").write_text(source)
    for f in ("boundary.rs", "controls.rs"):
        shutil.copyfile(HERE/f, w/f)
    study.command(study.FLAGS + ["--crate-type=lib", "--emit=obj", "boundary.rs",
                                 "-o", "boundary.o"], w)
    (w/"edge.rs").write_text((w/"carry/read.rs").read_text().replace("carry_", "edge_"))
    args = args + ["-Clink-arg=boundary.o"]
    if memory:
        exe = study.link(w, args, ORDER, "memory")
        study.command([exe, "check"], w)
        report = study.command([exe, "0", *apps], w)
        (w/"memory.txt").write_text(report)
        print(report)
    else:
        study.link(w, args+["-Clinker="+str(study.HERE/"relink.py")], ORDER, "order0")


# This is an observed, deliberately strict Darwin schedule, including
# both returning edges. Review new output before updating it.
def schedule(w, name):
    receipt = json.loads((w/"carry/lanes.selection.json").read_text())
    selected = {s["function"]: [word[2:] for word in s["words"]]
                for s in receipt["assembly"]["selections"]}
    step = selected["split"]
    finish = selected["finish"]
    assert step == "ad400c02 4e205842 4e205863 4e228400 4e238421".split()
    assert finish == ["6e303802", "0e023c41"]
    if name == "pair":
        duo, both = selected["duo"], selected["both"]
        assert duo == ("ad400c02 ad411404 4e205842 4e205863 4e205884 "
                       "4e2058a5 4e248442 4e258463 4e228400 4e238421").split()
        assert both == "6e303802 6e303823 0e023c41 0e023c62 8b020021".split()
        # Round down to pairs, use 120-word groups, flush, advance, reset.
        code = ("f240043f 54000080 52800080 d2800001 d65f03c0 aa0103e9 aa0003ea "
                "721d712b 540004e0 5280000e d2800008 52800f0c 1400000a").split()
        code += both + ("8b080028 0b0e01ae 6b0b01df 54000362 4b0e016f 7101e1ff "
                        "1a8c31ed 2a0e03ee 6f00e400 6f00e401 710021ff 54fffe03 "
                        "8b0e0d40 aa0d03ef").split()
        code += duo + "91010000 510021ef 71001dff 54fffe68 17ffffdf".split()
        # Handle a final single row separately from a new zero seed.
        code += ("d2800008 37100089 d2800000 aa0803e1 d65f03c0 927d7129 "
                 "8b090d40 6f00e400 6f00e401").split()
        return code + step + ["d2800000"] + both + ["8b080021", "d65f03c0"]
    # Reject incomplete rows, handle empty, set batch limit 124 words.
    code = ("f240043f 54000080 52800080 d2800001 d65f03c0 aa0103e9 "
            "34000509 aa0003ea 5280000b d2800008 52800f8c 1400000c").split()
    # Flush v0 then v1, update the total and the outer index.
    code += finish + ["aa0103eb", "4ea11c20"] + finish
    code += "8b080168 8b010108 0b0e01ab 6b09017f 540002a2".split()
    # min(remaining,124), reset both vectors, guard and form the view.
    code += ("4b0b012f 7101f1ff 1a8c31ed 2a0b03ee 6f00e400 6f00e401 "
             "710011ff 54fffdc3 8b0e0d40 aa0d03eb").split()
    # Back by eight words to LDP while >=4 words remain, else flush.
    code += step + "91008000 5100116b 71000d7f 54ffff08 17ffffe2".split()
    return code + "d2800000 aa0803e1 d65f03c0 d2800000 d2800001 d65f03c0".split()


def inspect(w, exe, name):
    expected = schedule(w, name)
    def check(text):
        records = re.findall(r"^\s*([a-f0-9]+):\s+([a-f0-9]{8})\s", text, re.M)
        assert len(records) == len(expected)
        start = int(records[0][0], 16)
        for i, (pc, word) in enumerate(records):
            assert int(pc, 16) == start+4*i and expected[i] == word, (pc, expected[i], word)
        return start
    if name == "pair":
        check((w/"carry/read.value_pair.leaf.txt").read_text())
    listing = study.command(["llvm-objdump", "--disassemble-symbols=_carry_value_"+name, exe], w)
    (w/(exe.name+"."+name+".txt")).write_text(listing)
    address = check(listing)
    print(exe.name, name, hex(address), len(expected), "words")
    edges = ("91010000", "54fffe68", "17ffffdf") if name == "pair" else ("91008000", "54ffff08", "17ffffe2")
    for word in ("6f00e401", "4e238421", *edges, "6e303802"):
        assert word in listing
        try:
            check(listing.replace(word, "d503201f", 1))
        except AssertionError:
            continue
        raise AssertionError("accepted changed word "+word)
    return address


def check_guards(w, exe):
    # The first branch skips every load for lengths 0..3 or 0..7.
    # Require a direct edge to the bounds status and return.
    for symbol, test, branch in (("seed", "f27e743f", "540002e0"),
                                 ("pair_seed", "f27d703f", "54000380")):
        text = study.command(["llvm-objdump", "--disassemble-symbols=_carry_"+symbol, exe], w)
        code = re.findall(r"^\s*([a-f0-9]+):\s+([a-f0-9]{8})\s", text, re.M)
        assert [word for _, word in code[:2]] == [test, branch]
        target = int(code[1][0], 16) + 4*((int(branch, 16) >> 5) & 0x7ffff)
        assert int(code[-2][0], 16) == target and int(code[-1][0], 16) == target+4
        assert [word for _, word in code[-2:]] == ["52800020", "d65f03c0"]


def measure(w, apps):
    exes = [w/f"order{i}" for i in range(4)]
    for name in ("run", "pair"):
        assert len(set(inspect(w, p, name) for p in exes)) > 1
    for p in exes:
        check_guards(w, p)
        study.command([p, "check"], w)
    with (w/"samples.csv").open("x") as out:
        print("link,trial,app,case,arm,ns", file=out)
        for trial in range(32):
            for j in range(4):
                i = (trial+j) % 4
                data = study.command([exes[i], str(trial), *apps], w)
                assert len(data.splitlines()) == 96
                for line in data.splitlines():
                    print(i, line, sep=",", file=out)
            out.flush()


if __name__ == "__main__":
    assert __debug__
    work = Path(sys.argv[1]).resolve()
    study.build(work)
    build(work)
    check_bound(work)
    for memory in (True, False):
        args, apps = study.applications(work, Path(os.environ["IBEX3"]).resolve(), memory)
        link(work, args, apps, memory)
    measure(work, apps)
