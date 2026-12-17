"""Compare ordered and split schedules on actual Ibex3 live vectors."""
import json
import os
from pathlib import Path
import shutil
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"extent"))
import vectors as v

study = v.study
PIN = "50b85f3ea7be57a1d49d9857640cffc0d91942ee43c027793f6f6639e8e0df3c"
SCHEDULES = dict(partial="4+count", ordered="4", one="1", two="2", eight="8+count", serial="8", rotate="1")
RUST = ["r1", "r4", "r4p", "r8", "r8p", "rot", "widen"]


def build(w):
    w.mkdir()
    prior = w.parent/"observations"
    shutil.copytree(prior/"old", w/"old")
    (w/"free").symlink_to(prior/"free", target_is_directory=True)
    (w/"words.lsrk").write_bytes((HERE.parent/"observations/words.lsrk").read_bytes())
    (w/"read.lsrk").write_bytes((prior/"read.lsrk").read_bytes())
    for name, spec in SCHEDULES.items():
        flags = [os.environ["LASER"], "build", "read.lsrk", "--release", "--json",
                 "--symbol-prefix", name+"_", "--prove-asm", "--asm-only", "words.joined",
                 "--codegen-group", "read,words", "--value-result",
                 "read.tally,read.cleared,words.empty", "--value-calls",
                 "--require-loop-words", "read.value_tally=words.joined",
                 "--unroll-loop", "read.tally="+spec, "--emit-abi", name, "--static-lib", name+"/lib.a"]
        if name == "rotate":
            (w/"read.lsrk").write_bytes((HERE.parent/"reference/empty/read.lsrk").read_bytes() +
                                        (HERE/"rotate.lsrk").read_bytes())
            flags += ["--emit-caller", "read.cleared,read.tally"]
        else:
            flags += ["--fixed-view", "read.cleared=4", "--model-reference", "old/read.lsrk", "--require-model-reference-id", PIN,
                      "--emit-caller", "read.cleared,ref.read.cleared,read.tally,ref.read.tally",
                      "--require-model-eq", "read.cleared=ref.read.cleared,read.tally=ref.read.tally"]
        receipt = json.loads(study.command(flags, w))
        proof = receipt["caller_model"]
        shape = receipt["native"]["loop_words"]
        width = int(spec[0])
        assert proof["schedule"]["width"] == shape["width"] == width
        assert proof["schedule"]["c_copies_per_loop_site"] == width + (width > 1)
        assert proof["schedule"]["native_verified"] is False and not receipt["linked_verified"]
        assert bool(proof["schedule"]["partial"]) == ("+" in spec)
        assert len(shape["selected_offsets"]) == width + (width > 1)
        print(name, shape["instructions"], shape["cleanup_instructions"], receipt["elapsed_ms"])
        if name != "rotate":
            assert proof["schedule"]["portable"] == "Live.schedule_portable"
            assert [p["scheduled_rewrite"] for p in proof["model_equalities"] if "scheduled_rewrite" in p] == [
                "Current.M_read.F_tally.scheduled_agrees"]
            assert proof["reference"]["pinned"] and proof["reference"]["id"] == PIN
            check = w/(name+".lean")
            files = [w/name/"caller.lean", HERE.parent/"reference/empty/Emitter.lean",
                     v.HERE/"Consume.lean", v.HERE/"Tally.lean", HERE/"Use.lean"]
            check.write_bytes(b"".join(p.read_bytes() for p in files))
            out = study.command(["lean", "-j2", "-DwarningAsError=true", check], HERE.parents[3]/"lean/LaserCheck")
            assert "scheduled_short" in out and "scheduled_tally" in out and "scheduled_reference" in out and "sorryAx" not in out
    (w/"read.lsrk").write_bytes((prior/"read.lsrk").read_bytes())


def apps(w):
    return [w.parent/"observations"/(n+".ibc") for n in ("mini-react-runtime", "sloppy-react-dashboard")]


def emitter(w, prior, bc):
    # Rebuild the existing four integration sites with this exact archive.
    src = w/"ibex-aot/src"
    if not src.exists():
        shutil.copytree(prior/"ibex-aot/src", src)
        (w/"ibex-vm").symlink_to((prior/"ibex-vm").resolve(), target_is_directory=True)
    old = (prior/"ibex-aot/src/emit.rs").read_text()
    base, _ = old.split('#[path="../../inline_widen.rs"] mod k;')
    assert base.count("k_empty(") == 4
    (src/"emit.rs").write_text(base + """#[path="../../partial/read.rs"] mod k;
pub static CALLS: std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
#[inline(always)] fn k_empty(s:&RegSet)->bool {
    CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    k::fixed_4_cleared(s.borrowed()) != 0
}
""")
    [libc] = bc.parent.glob("liblibc-*.rlib")
    study.command(study.FLAGS + ["--crate-name", "selected", "--crate-type=rlib",
                  "-L", f"dependency={bc.parent}", "--extern", "libc="+str(libc),
                  "--extern", "ibex_bc="+str(bc), src/"lib.rs"], w)
    return ["--extern", "selected="+str(w/"libselected.rlib")]


def link(w):
    prior = w.parent/"observations"
    libs = study.engine(Path(os.environ["IBEX3"]).resolve())
    for name, src in [("matched", HERE), ("widen", HERE.parent/"observations")]:
        study.command(study.FLAGS+["--crate-type=lib", "--emit=obj", src/(name+".rs"), "-o", name+".o"], w)
    for name in RUST:
        binding = (w/"one/read.rs").read_text().replace('"one_', '"'+name+'_')
        (w/(name+".rs")).write_text(binding)
    for name in ("neon.rs", "pairs.rs"):
        shutil.copyfile(prior/name, w/name)
    old = (study.HERE/"driver.rs").read_text()
    driver = (HERE/"driver.rs").read_text()
    driver = driver.replace("// INSERT PAIRED TIMER", old[old.index("fn run("):old.index("fn batch(")])
    (w/"driver.rs").write_text(driver.replace("// INSERT MAIN", old[old.index("fn main("):]))
    args = study.FLAGS+["-Clto=fat", "-L", f"dependency={libs['ibex_bc'].parent}",
                       "--extern", "ibex_bc="+str(libs["ibex_bc"]),
                       "--extern", "ibex_aot="+str(libs["ibex_aot"]),
                       "--extern", "layout="+str(prior/"liblayout.rlib"),
                       "-C", "link-arg=widen.o", "-C", "link-arg=matched.o"]
    archives = [*SCHEDULES, "free"]
    memory = args+["--cfg", 'feature="memory"'] + emitter(w, prior, libs["ibex_bc"])
    exe = study.link(w, memory, archives, "memory")
    study.command([exe, "check"], w)
    (w/"memory.txt").write_text(study.command([exe, "0", *apps(w)], w))
    linker = w/"relink.py"
    old = (study.HERE/"relink.py").read_text()
    assert old.count("assert len(indices) == 7") == 1 and len(archives) == 8
    linker.write_text(old.replace("assert len(indices) == 7", "assert len(indices) == 8"))
    linker.chmod(0o755)
    study.link(w, args+["-Clinker="+str(linker)], archives, "order0")

def inspect(w, exes):
    import runpy
    symbols = runpy.run_path(str(HERE.parent/"observations/run.py"))["symbols"]
    key = "partial_fixed_4_cleared"
    prior = w.parent/"observations/total/lib.a"
    old = "total_fixed_4_cleared"
    predicate = symbols(w, prior, [old])[old][1]
    assert len(predicate) == 7
    for image in ("partial/lib.a", "memory"):
        assert symbols(w, image, [key])[key][1] == predicate
    expected = {}
    for name in [*SCHEDULES, "free"]:
        func = name+"_value_tally"
        expected.update(symbols(w, name+"/lib.a", [func]))
    expected.update(symbols(w, "matched.o", [n+"_value_tally" for n in RUST[:-1]]))
    expected.update(symbols(w, "widen.o", ["widen_value_tally"]))
    copies = [symbols(w, exe, expected) for exe in exes]
    block = "ad400400 4ea11c02 6e303842 0e023c40".split()
    for func, (_, words) in expected.items():
        name = func.split("_")[0]
        for copy in copies:
            address, linked = copy[func]
            assert linked[:len(words)] == words, name
            # Mach-O can append a zero word after the final return
            # to reach the next eight-byte boundary.
            if len(linked) != len(words):
                assert words[-1] == "d65f03c0" and linked[len(words):] == ["00000000"]
                assert (address + 4*len(linked)) % 8 == 0
        positions = {copy[func][0] for copy in copies}
        hits = [4*i for i in range(len(words)) if words[i:i+4] == block]
        if name in SCHEDULES:
            receipt = json.loads((w/name/"selection.json").read_text())
            assert hits == sorted(receipt["native"]["loop_words"]["selected_offsets"])
            assert len(positions) > 1
        elif name not in ("free", "widen"):
            assert hits
        print(name, len(words), "words", hits, sorted(positions))
    for exe in exes:
        study.command([exe, "check"], w)


def measure(w):
    exes = [w/f"order{i}" for i in range(4)]
    inspect(w, exes)
    with (w/"samples.csv").open("x") as out:
        print("link,trial,app,case,arm,ns", file=out)
        for trial in range(68):
            for j in range(4):
                i = (trial+j) % 4
                rows = study.command([exes[i], str(trial), *apps(w)], w).splitlines()
                assert len(rows) == 136
                for row in rows:
                    print(i, row, sep=",", file=out)
            out.flush()


def results(w):
    ratios = ("partial/one partial/ordered partial/r4p ordered/r4 one/r1 rotate/rot "
              "partial/two partial/eight partial/rotate partial/free partial/widen "
              "partial/horizontal partial/ship eight/widen eight/r4p ordered/one "
              "eight/serial serial/r8 eight/r8p eight/ship").split()
    v.summary.joint.summarize(w/"samples.csv", ["app", "case"], ratios, 68, 17, cases=8)


if __name__ == "__main__":
    assert __debug__
    if len(sys.argv) == 1:
        results(HERE)
        sys.exit()
    work = Path(sys.argv[2]).resolve()/"unroll"
    if sys.argv[1] == "build":
        build(work)
        link(work)
    else:
        {"link": link, "measure": measure, "results": results}[sys.argv[1]](work)
