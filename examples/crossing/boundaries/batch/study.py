"""Build and measure the exact same helper at four extraction depths."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
BYTECODE = HERE.parents[2]/"ibex3/bytecode"
sys.path.insert(0, str(BYTECODE))
from scan import engine

FLAGS = ["rustc", "+1.99.1", "--edition=2024", "-Copt-level=3", "-Ctarget-cpu=native",
         "-Cpanic=abort", "-Ccodegen-units=1", "-Cembed-bitcode=yes"]
ARMS = ["plain", "slow", "lone", "fast", "repeat", "wide", "portable"]
PAIRS = "words.local,read.batch,read.score,words.length,read.cleared,words.empty"
RUNS = 36


def command(args, cwd):
    return subprocess.check_output(args, text=True, cwd=cwd)


def build(w):
    w.mkdir()
    for file in ("read.lsrk", "words.lsrk"):
        shutil.copyfile(HERE/file, w/file)
    proof = None
    for arm in ARMS:
        args = [os.environ["LASER"], "build", "read.lsrk", "--release", "--json",
                "--symbol-prefix", arm+"_", "--emit-abi", arm, "--static-lib", arm+"/lib.a"]
        if arm == "portable":
            args += ["--portable-blocks"]
        elif arm == "wide":
            args += ["--prove-asm", "--asm-only", "words.count,words.wide",
                     "--require-loop-words", "read.value_twice=words.wide"]
        else:
            args += ["--prove-asm", "--asm-for", "score"]
        if arm != "lone":
            args += ["--codegen-group", "read,words"]
        pairs = {"plain": "words.body,words.extracted", "wide": "read.twice,words.two"}
        args += ["--value-result", pairs.get(arm, PAIRS)]
        if arm not in ("plain", "slow"):
            args += ["--value-calls"]
        if arm in ("fast", "repeat", "slow"):
            args += ["--require-loop-words", "read.value_batch=words.count" +
                     ("" if arm == "slow" else "@11"), "--require-object-leaf", "words.value_local"]
        if arm == "plain":
            args += ["--require-loop-words", "words.value_body=words.count@11",
                     "--require-object-leaf", "words.value_extracted"]
        start = time.monotonic()
        data = json.loads(command(args, w))
        elapsed = time.monotonic()-start
        sections = command(["llvm-objdump", "-h", arm+"/lib.a"], w)
        size = sum(int(n, 16) for n in re.findall(r"\b__text\s+([a-f0-9]+)", sections))
        assert size
        native = data["native"]
        print(arm, "wall", round(elapsed, 3), "proof ms", sum(m["proof_ms"] for m in data["modules"]),
              "text", size, "cycle", (native["loop_words"] or {}).get("instructions"),
              "edges", native["value_edges"], flush=True)
        if arm not in ("portable", "wide"):
            packet = (w/arm/"words.selection.lean").read_bytes()
            if proof is not None:
                assert proof == packet
            proof = packet
        if arm == "fast":
            assert size <= 2*slow
        if arm == "slow":
            slow = size


def partial(w):
    # Omitting the innermost listed call restores a pointer to a
    # compiler temporary. Isolate this from the timing arms.
    args = [os.environ["LASER"], "build", "read.lsrk", "--release", "--json",
            "--asm-for", "score", "--prove-asm", "--codegen-group", "words,read",
            "--value-result", "read.batch,read.score", "--value-calls",
            "--require-loop-words", "read.value_batch=words.count"]
    observed = json.loads(command(args+["--emit-abi", "partial", "--static-lib", "partial/lib.a"], w))
    print("partial cycle", observed["native"]["loop_words"]["instructions"])
    for arm in ("slow", "fast"):
        info = json.loads((w/arm/"selection.json").read_text())
        bound = min(11, info["native"]["loop_words"]["instructions"]-1)
        trial = [os.environ["LASER"], "build", "read.lsrk", "--release", "--json", "--prove-asm",
                 "--asm-for", "score", "--codegen-group", "read,words", "--value-result", PAIRS,
                 "--require-loop-words", f"read.value_batch=words.count@{bound}",
                 "--emit-abi", "refused", "--static-lib", "refused/lib.a"]
        if arm == "fast":
            trial += ["--value-calls"]
        p = subprocess.run(trial, cwd=w, text=True, capture_output=True)
        assert p.returncode and f"exceeds {bound}" in (p.stdout+p.stderr) and not (w/"refused").exists()


def applications(w, root, memory):
    libs = engine(root)
    apps = []
    for name in ("mini-react-runtime", "sloppy-react-dashboard"):
        path = w/(name+".ibc")
        command([libs["ibex3c"], root/f"bench/apps/{name}.tsx", "-o", path], w)
        apps.append(path)
    src = w/"ibex-aot/src"
    if not src.exists():
        shutil.copytree(root/"crates/ibex-aot/src", src)
        (w/"ibex-vm").symlink_to(root/"crates/ibex-vm", target_is_directory=True)
    base = root/"crates/ibex-aot/src"
    analyze = (base/"analyze.rs").read_text()
    emit = (base/"emit.rs").read_text()
    assert hashlib.sha256(analyze.encode()).hexdigest() == (
        "2e7d2b5ec8bf17b2fa10ca927d1e8c85dc5f0eb2e1c99fe9df9c0678fdb7c2d4")
    assert hashlib.sha256(emit.encode()).hexdigest() == (
        "0279518f4168235e4ec454a79e5dafb1223372193b871c256d11e7d81f79d369")
    field = "pub struct RegSet([u64; 4]);"
    assert analyze.count(field) == 1
    layout = analyze.replace(field, "#[repr(transparent)]\n"+field) + """
impl RegSet {
    pub fn rows(xs: &[Self]) -> &[[u64; 4]] {
        // A single transparent field, identical size and alignment. All bits
        // are valid. Keep the same allocation, element count and shared
        // lifetime. The slice pointer is non-null even for the empty case.
        unsafe { std::slice::from_raw_parts(xs.as_ptr().cast(), xs.len()) }
    }
}
"""
    integrated, count = re.subn(r"\b(regs|entry_live|live_after)\.is_empty\(\)", r"k_empty(\1)", emit)
    assert count == 4
    integrated += """
#[allow(dead_code,unused_imports)]
#[path="../../fast/read.rs"] mod k;
#[cfg(feature="memory")]
pub static CALLS:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
#[inline(always)]
fn k_empty(s:RegSet)->bool {
    #[cfg(feature="memory")]
    CALLS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
    k::value_cleared(&s.words()).unwrap()!=0
}
"""
    deps = libs["ibex_aot"].parent
    [libc] = deps.glob("liblibc-*.rlib")
    flags = FLAGS + (["--cfg", 'feature="memory"'] if memory else [])
    for name in ("control", "layout", "integrated"):
        (src/"analyze.rs").write_text(analyze if name == "control" else layout)
        (src/"emit.rs").write_text(integrated if name == "integrated" else emit)
        command(flags + ["--crate-name", name, "--crate-type=rlib", "-L", f"dependency={deps}",
                         "--extern", "libc="+str(libc), "--extern", "ibex_bc="+str(libs["ibex_bc"]),
                         src/"lib.rs"], w)
        libs[name] = w/f"lib{name}.rlib"
    command(FLAGS + ["--crate-type=lib", "--emit=obj", HERE/"external.rs", "-o", "external.o"], w)
    (w/"external.rs").write_text((w/"fast/read.rs").read_text().replace("fast_", "external_"))
    shutil.copyfile(BYTECODE/"pairs.rs", w/"pairs.rs")
    shutil.copyfile(HERE/"driver.rs", w/"driver.rs")
    args = flags + ["-Clto=fat", "-L", f"dependency={deps}", "-C", "link-arg=external.o"]
    for name in ("ibex_bc", "ibex_aot", "control", "layout", "integrated"):
        args += ["--extern", f"{name}={libs[name]}"]
    return args, apps

def link(w, args, order, tag):
    exe = w/tag
    links = [f"-Clink-arg={arm}/lib.a" for arm in order]
    command(args + links + ["driver.rs", "-o", exe], w)
    return exe


def inspect(w, exe):
    direct = None
    mapping = {"plain_value_body":"words.value_body", "plain_value_extracted":"words.value_extracted",
               "fast_value_local":"words.value_local", "fast_value_batch":"read.value_batch",
               "repeat_value_batch":"read.value_batch", "wide_value_twice":"read.value_twice",
               "slow_value_batch":"read.value_batch", "external_value_batch":None, "lone_value_batch":None}
    for symbol, name in mapping.items():
        listing = command(["llvm-objdump", "--disassemble-symbols=_"+symbol, exe], w)
        (w/(exe.name+"."+symbol+".txt")).write_text(listing)
        def words(text):
            return re.findall(r"^\s*([a-f0-9]+):\s+([a-f0-9]{8})\s", text, re.M)
        actual = words(listing)
        assert actual and all(int(a, 16) == int(actual[0][0], 16)+4*i for i, (a, _) in enumerate(actual))
        code = [op for _, op in actual]
        if name:
            arm = symbol.split("_")[0]
            leaf = (w/arm/(name+".leaf.txt")).read_text()
            assert [op for _, op in words(leaf)] == code
        if symbol == "lone_value_batch":
            assert re.search(r"\bbl\s+0x[a-f0-9]+ <_lone_value_length>", listing)
        if symbol == "fast_value_batch":
            primary = int(actual[0][0], 16)
        stack = len(re.findall(r"\bsp\b", listing))
        if symbol == "plain_value_body":
            direct = code
        if symbol.startswith(("plain_", "fast_", "repeat_")):
            assert direct == code and not stack
        print(exe.name, symbol, actual[0][0], len(code), stack,
              hashlib.sha256(bytes.fromhex("".join(code))).hexdigest())
    return primary


def measure(w):
    apps = [w/(name+".ibc") for name in ("mini-react-runtime", "sloppy-react-dashboard")]
    exes = [w/f"order{i}" for i in range(4)]
    assert len(set(inspect(w, p) for p in exes)) > 1
    for p in exes:
        command([p, "check"], w)
    with (w/"samples.csv").open("x") as out:
        print("link,trial,app,case,arm,ns", file=out)
        for trial in range(RUNS):
            for j in range(4):
                i = (trial+j) % 4
                data = command([exes[i], str(trial), *apps], w)
                assert len(data.splitlines()) == 76
                for line in data.splitlines():
                    print(i, line, sep=",", file=out)
            out.flush()


if __name__ == "__main__":
    assert __debug__
    root = Path(os.environ["IBEX3"]).resolve()
    work = Path(sys.argv[1]).resolve()
    build(work)
    partial(work)
    check = work/"limits.lean"
    check.write_bytes((work/"wide/words.selection.lean").read_bytes()+(HERE/"limits.lean").read_bytes())
    command(["lean", check], HERE.parents[3]/"lean/LaserCheck")
    for instrument in (True, False):
        args, apps = applications(work, root, instrument)
        if instrument:
            exe = link(work, args, ARMS, "memory")
            command([exe, "check"], work)
            print(command([exe, "0", *apps], work))
        else:
            link(work, args+["-Clinker="+str(HERE/"relink.py")], ARMS, "order0")
    measure(work)
