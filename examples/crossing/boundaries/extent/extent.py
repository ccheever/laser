"""Specialize a real Ibex3 predicate, preserving the previous controls."""
import csv
import json
import os
from pathlib import Path
import re
from statistics import median
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"reference/empty"))
from emitter import inspect, study, summary, prepare
PIN = "2c07f4e94a53e71aab6e123c65c35cdf5a24860e30a281bccac6c09cf6722023"


def build(w, out):
    args = [os.environ["LASER"], "build", "read.lsrk", "--release", "--json",
            "--symbol-prefix", "fast_", "--prove-asm", "--asm-only", "words.count,words.joined",
            "--codegen-group", "read,words", "--value-result", study.PAIRS, "--value-calls",
            "--require-loop-words", "read.value_batch=words.count@11",
            "--require-object-leaf", "read.value_cleared,words.value_local,read.fixed_4_cleared",
            "--model-reference", str(study.HERE/"read.lsrk"), "--require-model-reference-id", PIN,
            "--emit-caller", "read.cleared,ref.read.cleared",
            "--require-model-eq", "read.cleared=ref.read.cleared", "--fixed-view", "read.cleared=4",
            "--emit-abi", out, "--static-lib", out+"/lib.a"]
    receipt = json.loads(study.command(args, w))
    m = receipt["caller_model"]
    [p] = m["fixed_views"]
    [abi] = receipt["native"]["fixed_views"]
    assert m["reference"]["pinned"] and p["total"] == abi["theorem"]
    assert p["words"] == abi["words"] == 4 and p["root"] == abi["root"] == "read.cleared"
    assert not receipt["linked_verified"] and not abi["abi_verified"]
    compare_checked(w, out)


def compare_checked(w, out):
    receipt = json.loads((w/out/"selection.json").read_text())
    prior = json.loads((w/"fast/selection.json").read_text())
    for symbol in ("fast_value_cleared", "fast_cleared"):
        def code(archive):
            # The ordinary checked entry has a stack frame for the result slot.
            text = study.command(["llvm-objdump", "--disassemble-symbols=_"+symbol, archive], w)
            return re.findall(r"^\s*[a-f0-9]+:\s+([a-f0-9]{8})\s", text, re.M)
        old = code("fast/lib.a")
        assert old and old == code(out+"/lib.a")
    print("ms before/after", prior["elapsed_ms"], receipt["elapsed_ms"])
    print("fixed", inspect(w, out+"/lib.a", "fast_fixed_4_cleared"))


ARMS = ["extent" if a == "fast" else a for a in study.ARMS]
TRIALS = 48


def driver():
    old = (study.HERE/"driver.rs").read_text()
    start = old[:old.index("    let pooled: Vec<_>")]
    start = start.replace('#[path = "fast/read.rs"]', '#[path = "extent/read.rs"]')
    start = start.replace("let a = layout::analyze::analyze_function(&module", "let a = fixed::analyze::analyze_function(&module")
    start = start[:start.index("macro_rules! original")] + start[start.index("fn measure("):]
    end = old[old.index("    let text = ibex_aot::emit_c_module"):]
    check = "    assert_eq!(text, integrated::emit_c_module(bytes).unwrap());"
    assert check in end
    end = end.replace(check, check+"\n"+"\n".join(check.replace("integrated", n) for n in ("fixed", "matched")))
    end = end.replace('("fast", &mut || {', '''("fixed", &mut || {
                black_box(fixed::emit_c_module(data()).unwrap()).len() as u64
            }),
            ("matched", &mut || {
                black_box(matched::emit_c_module(data()).unwrap()).len() as u64
            }),
            ("checked_copy", &mut || {''')
    return start + (HERE/"scans.rs").read_text() + end


def applications(w, memory):
    # The previous driver leaves a copy of the integrated Rust sources.
    # Build two additional versions with the same flags and import graph.
    args, apps = study.applications(w, Path(os.environ["IBEX3"]).resolve(), memory)
    src = w/"ibex-aot/src"
    flags = args[:args.index("-Clto=fat")]
    externs = [Path(s.split("=", 1)[1]) for s in args if s.startswith("ibex_bc=")]
    [bc] = externs
    [libc] = bc.parent.glob("liblibc-*.rlib")
    study.command(study.FLAGS + ["--crate-type=lib", "--emit=obj", HERE/"matched.rs", "-o", "matched.o"], w)
    args += ["-C", "link-arg=matched.o"]
    analyze = (src/"analyze.rs").read_text()
    (src/"analyze.rs").write_text(analyze + """
impl RegSet {
    #[inline(always)]
    pub fn borrowed(&self) -> &[u64; 4] { &self.0 }
}
""")
    integrated = (src/"emit.rs").read_text()
    base = integrated[:integrated.index('#[path="../../fast/read.rs"]')]
    assert base.count("k_empty(") == 4
    base = base.replace("k_empty(", "k_empty(&")
    variants = {
        "fixed": '''#[path="../../extent/read.rs"] mod k;
#[inline(always)]
fn k_empty(s:&RegSet)->bool { k::fixed_4_cleared(s.borrowed()) != 0 }
''',
        "matched": '''unsafe extern "C" { fn matched_empty(xs:&[u64; 4])->u64; }
#[inline(always)]
fn k_empty(s:&RegSet)->bool { unsafe { matched_empty(s.borrowed()) != 0 } }
''',
    }
    for name, body in variants.items():
        (src/"emit.rs").write_text(base+body)
        study.command(flags + ["--crate-name", name, "--crate-type=rlib", "-L", f"dependency={bc.parent}",
                             "--extern", "libc="+str(libc), "--extern", "ibex_bc="+str(bc), src/"lib.rs"], w)
        args += ["--extern", f"{name}={w}/lib{name}.rlib"]
    (w/"driver.rs").write_text(driver())
    return args, apps


def link(w):
    for memory in (True, False):
        args, apps = applications(w, memory)
        if memory:
            exe = study.link(w, args, ARMS, "memory")
            study.command([exe, "check"], w)
            report = study.command([exe, "0", *apps], w)
            assert len(report.splitlines()) == 28
            (w/"memory.txt").write_text(report)
        else:
            study.link(w, args+["-Clinker="+str(study.HERE/"relink.py")], ARMS, "order0")


def check(w):
    import subprocess
    target = w/"Consumer.lean"
    preamble = (w/"extent/caller.lean").read_text()+(HERE.parent/"reference/empty/Emitter.lean").read_text()
    theorem = (HERE/"Consume.lean").read_text()
    def replay(body, error=None):
        target.write_text(preamble+body)
        p = subprocess.run(["lean", "-DwarningAsError=true", target], text=True, stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT, cwd=HERE.parents[3]/"lean/LaserCheck", timeout=45)
        if error is None:
            assert not p.returncode and "Ibex.emit_branch" in p.stdout and "sorryAx" not in p.stdout, p.stdout
        else:
            assert p.returncode and error in p.stdout, p.stdout
    replay(theorem)
    # A permutation preserves a bitwise OR but breaks the projection.
    replay(theorem.replace(":= [r.a,r.b,r.c,r.d]", ":= [r.b,r.a,r.c,r.d]"), "unsolved goals")
    fields = ["!frame && !q", "frame || q", "!q", "handlers && !q"]
    old = ", ".join(fields)
    assert theorem.count(old) == 1
    for i in range(4):
        changed = fields.copy()
        changed[i] = "!("+fields[i]+")"
        replay(theorem.replace(old, ", ".join(changed)), "mismatch")
    target.write_text(preamble+theorem)
    print("proved field order, predicate and observations; rejected permutation and four inverted decisions")


def measure(w):
    apps = [w/(name+".ibc") for name in ("mini-react-runtime", "sloppy-react-dashboard")]
    exes = [w/f"order{i}" for i in range(4)]
    for symbol, src in [("fast_fixed_4_cleared", "extent/lib.a"),
                        ("fast_value_cleared", "extent/lib.a"), ("matched_empty", "matched.o")]:
        _, words = inspect(w, src, symbol)
        if symbol == "fast_fixed_4_cleared":
            assert words == "a9400801 a9411003 aa020021 aa040063 aa030020 f100001f 1a9f17e0 d65f03c0".split()
        positions = set()
        for exe in exes:
            address, linked = inspect(w, exe, symbol)
            assert linked == words
            positions.add(address)
        if src != "matched.o":
            assert len(positions) > 1
        print(symbol, words, sorted(positions))
    for exe in exes:
        study.command([exe, "check"], w)
    with (w/"samples.csv").open("x") as out:
        print("link,trial,app,case,arm,ns", file=out)
        for trial in range(TRIALS):
            for j in range(4):
                i = (trial+j) % 4
                rows = study.command([exes[i], str(trial), *apps], w).splitlines()
                assert len(rows) == 28
                for row in rows:
                    print(i, row, sep=",", file=out)
            out.flush()


def results(path):
    cells = {}
    with path.open() as f:
        for row in csv.DictReader(f):
            group = cells.setdefault((row["app"], row["case"]), {})
            link = group.setdefault(int(row["link"]), {})
            process = link.setdefault(int(row["trial"]), {})
            assert row["arm"] not in process and float(row["ns"]) > 0
            process[row["arm"]] = float(row["ns"])
    assert len(cells) == 4
    for (app, case), group in sorted(cells.items()):
        print(app, case)
        arms = ["fixed", "checked_copy", "matched", "ship"]
        arms.extend(["control", "layout"] if case == "emit" else
                    ["checked", "fixed_copy", "matched_copy", "inline"])
        assert set(group) == set(range(4))
        for link in group.values():
            assert set(link) == set(range(TRIALS))
            assert all(set(p) == set(arms) for p in link.values())
        print("ns", {k: round(median(median(p[k] for p in link.values())
                                    for link in group.values()), 2) for k in arms})
        for arm in arms[1:]:
            summary.joint.compare(group, "fixed/"+arm)
        if case == "queries":
            summary.joint.compare(group, "checked/checked_copy")
            summary.joint.compare(group, "matched/matched_copy")


if __name__ == "__main__":
    assert __debug__
    w = HERE
    if len(sys.argv) > 1:
        w = Path(sys.argv[1]).resolve()
        prepare(w)
        build(w, "extent")
        check(w)
        link(w)
        measure(w)
    results(w/"samples.csv")
