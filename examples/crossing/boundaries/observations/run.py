"""Check both proof terms, all live sets and both complete Ibex3 emissions."""
import os
import re
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"extent"))
import extent
import vectors as v

study = v.study
PIN = "50b85f3ea7be57a1d49d9857640cffc0d91942ee43c027793f6f6639e8e0df3c"
CONTROLS = {
    "scan": "widen whole free flat simd horizontal across inline ship",
    "emit": "widen simd inline_widen matched fixed copy control layout ship",
}


def build(w):
    w.mkdir()
    v.build(w, PIN)
    previous = (w/"words.lsrk").read_text()
    for arm, directory in (("simd", HERE.parent/"reductions"), ("total", HERE)):
        (w/"words.lsrk").write_bytes((directory/"words.lsrk").read_bytes())
        receipt = v.select(w, arm, PIN)
        m = receipt["caller_model"]
        assert m["reference"]["pinned"] and m["reference"]["id"] == PIN
        assert len(m["model_equalities"]) == 2 and not receipt["linked_verified"]
        assert len(m.get("observations", [])) == int(arm == "total")
        print(arm, receipt["elapsed_ms"], "ms")
    [obs] = m["observations"]
    assert obs["scope"] == "zero_branch" and obs["raw_equality"] is False
    v.prove(w, "total")
    check = w/"Use.lean"
    check.write_bytes(b"import Lean\n"+(w/"total/caller.lean").read_bytes()+(HERE/"Use.lean").read_bytes())
    proof = study.command(["lean", "-DwarningAsError=true", check], HERE.parents[3]/"lean/LaserCheck")
    assert "sorryAx" not in proof
    print(proof.splitlines()[-2:])
    (w/"words.lsrk").write_text(previous)
    study.command([os.environ["LASER"], "build", "read.lsrk", "--release", "--json",
        "--symbol-prefix", "free_", "--portable-blocks", "--codegen-group", "read,words",
        "--value-result", "read.tally,read.cleared,words.empty", "--value-calls",
        "--require-object-leaf", "read.value_tally", "--emit-abi", "free", "--static-lib", "free/lib.a"], w)
    for name in ("extent", "fast", "plain", "wide"):
        (w/name).symlink_to(w.parent/name, target_is_directory=True)


def applications(w, memory):
    args, apps = extent.applications(w, memory)
    src = w/"ibex-aot/src"
    flags = args[:args.index("-Clto=fat")]
    [bc] = [Path(s.split("=", 1)[1]) for s in args if s.startswith("ibex_bc=")]
    [libc] = bc.parent.glob("liblibc-*.rlib")
    emit = (src/"emit.rs").read_text()
    base = emit[:emit.index('unsafe extern "C" { fn matched_empty')]
    assert base.count("k_empty(") == 4
    for name, path in (("observed", "total/read.rs"), ("prior", "simd/read.rs"),
                       ("paired", "widen_binding.rs"), ("inlined", "inline_widen.rs")):
        body = f'#[path="../../{path}"] mod k;\n'
        if name == "observed":
            body += """#[cfg(feature="memory")]
pub static OBSERVED: std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
"""
        body += "#[inline(always)] fn k_empty(s:&RegSet)->bool {\n"
        if name == "observed":
            body += '#[cfg(feature="memory")] OBSERVED.fetch_add(1,std::sync::atomic::Ordering::Relaxed);\n'
        op = "empty" if name == "inlined" else "fixed_4_cleared"
        (src/"emit.rs").write_text(base + body + f"k::{op}(s.borrowed()) != 0\n}}\n")
        study.command(flags + ["--crate-name", name, "--crate-type=rlib", "-L", f"dependency={bc.parent}",
                             "--extern", "libc="+str(libc), "--extern", "ibex_bc="+str(bc), src/"lib.rs"], w)
        args += ["--extern", f"{name}={w}/lib{name}.rlib"]
    old = (study.HERE/"driver.rs").read_text()
    driver = (HERE/"driver.rs").read_text()
    driver = driver.replace("// INSERT PAIRED TIMER", old[old.index("fn run("):old.index("fn batch(")])
    (w/"driver.rs").write_text(driver.replace("// INSERT MAIN", old[old.index("fn main("):]))
    return args + ["-C", "link-arg=flat.o", "-C", "link-arg=widen.o"], apps


def link(w):
    for name, directory in (("flat", v.HERE), ("widen", HERE)):
        study.command(study.FLAGS + ["--crate-type=lib", "--emit=obj",
                      directory/(name+".rs"), "-o", name+".o"], w)
        (w/(name+"_binding.rs")).write_text((w/"whole/read.rs").read_text().replace("whole_", name+"_"))
    code = (HERE/"widen.rs").read_text()
    (w/"inline_widen.rs").write_text(code[code.index("use core"):code.index("#[unsafe(no_mangle)]")])
    (w/"neon.rs").write_bytes((v.HERE/"neon.rs").read_bytes())
    libs = ["plain", "simd", "total", "whole", "extent", "free", "wide"]
    for memory in (True, False):
        args, apps = applications(w, memory)
        if memory:
            exe = study.link(w, args, libs, "memory")
            study.command([exe, "check"], w)
            (w/"memory.txt").write_text(study.command([exe, "0", *apps], w))
        else:
            study.link(w, args+["-Clinker="+str(study.HERE/"relink.py")], libs, "order0")


def symbols(w, image, names):
    flags = "--disassemble-symbols=" + ",".join("_"+s for s in names)
    text = study.command(["llvm-objdump", flags, image], w)
    found = {}
    for body in text.split("\n\n"):
        head = re.match(r"^[a-f0-9]+ <_(\w+)>:", body)
        if not head:
            continue
        name = head[1]
        assert name not in found
        rows = re.findall(r"^\s*([a-f0-9]+):\s+([a-f0-9]{8})\s", body, re.M)
        start = int(rows[0][0], 16)
        assert [int(a, 16) for a, _ in rows] == [start+4*i for i in range(len(rows))]
        assert not re.search(r"\b(bl|blr|sp)\b", body)
        found[name] = (start, [op for _, op in rows])
    assert set(found) == set(names), (image, set(names) ^ set(found))
    return found


def inspect(w, exes):
    objects = {
        "total/lib.a": ["total_value_tally", "total_fixed_4_cleared"],
        "simd/lib.a": ["simd_value_tally", "simd_fixed_4_cleared"],
        "whole/lib.a": ["whole_value_tally"],
        "free/lib.a": ["free_value_tally"],
        "extent/lib.a": ["fast_fixed_4_cleared", "fast_value_cleared"],
        "flat.o": ["flat_value_tally"],
        "matched.o": ["matched_empty"],
        "widen.o": ["widen_value_tally", "widen_fixed_4_cleared"],
    }
    expected = {}
    for image, names in objects.items():
        expected.update(symbols(w, image, names))
    copies = [symbols(w, exe, expected) for exe in exes]
    for name, (_, words) in expected.items():
        assert all(copy[name][1] == words for copy in copies), name
        positions = {copy[name][0] for copy in copies}
        if name.startswith("total_"):
            assert "ad400400 4ea11c02 6e303842 0e023c40" in " ".join(words)
            assert len(positions) > 1
        print(name, len(words), "words", sorted(positions))
    for exe in exes:
        study.command([exe, "check"], w)


def measure(w):
    exes = [w/f"order{i}" for i in range(4)]
    inspect(w, exes)
    apps = [w/(n+".ibc") for n in ("mini-react-runtime", "sloppy-react-dashboard")]
    with (w/"scan.csv").open("x") as scan, (w/"emit.csv").open("x") as emit:
        files = {"scan": scan, "emit": emit}
        for out in files.values():
            print("link,trial,app,case,arm,ns", file=out)
        for trial in range(40):
            for j in range(4):
                i = (trial+j) % 4
                rows = study.command([exes[i], str(trial), *apps], w).splitlines()
                assert len(rows) == 40
                for line in rows:
                    print(i, line, sep=",", file=files[line.split(",")[2]])
            scan.flush()
            emit.flush()


def results(w):
    for case, arms in CONTROLS.items():
        v.summary.joint.summarize(w/(case+".csv"), ["app", "case"],
                                  ["total/"+name for name in arms.split()], 40, 10)


if __name__ == "__main__":
    assert __debug__
    if len(sys.argv) == 1:
        results(HERE)
        sys.exit()
    work = Path(sys.argv[2]).resolve()/"observations"
    if sys.argv[1] == "build":
        build(work)
        link(work)
    else:
        {"link": link, "measure": measure, "results": results}[sys.argv[1]](work)
