"""What building costs, and how much there is to read. cost.py [COMPILER [ROUNDS]]: both programs in turn, wall clock and processor time, and all that lies on the disk afterwards."""
import os, re, resource, shutil, statistics as st, subprocess as sp, sys, tempfile, time
from pathlib import Path
HERE, tool, rounds = Path(__file__).resolve().parent, Path((sys.argv[1:] or [Path(__file__).resolve().parents[2] / "r"])[0], "laser.py").resolve(), int((sys.argv[2:] or [7])[0])
def size(d): return sum(f.stat().st_blocks * 512 for f in Path(d).rglob("*") if f.is_file())
def run(cmd, d, **env):
    a, t = resource.getrusage(resource.RUSAGE_CHILDREN), time.perf_counter()
    sp.run(cmd, cwd=d, check=True, capture_output=True, env={**os.environ, "TMPDIR": str(d), "LASER_CACHE": str(Path(d, "cache")), **env})
    b = resource.getrusage(resource.RUSAGE_CHILDREN)
    return time.perf_counter() - t, b.ru_utime + b.ru_stime - a.ru_utime - a.ru_stime, size(d)
CARGO = '[package]\nname = "json"\nversion = "0.1.0"\nedition = "2024"\n[lib]\npath = "lib.rs"\ncrate-type = ["cdylib"]\n[profile.release]\nlto = "fat"\ncodegen-units = 1\npanic = "abort"\n'
R = {}
for _ in range(rounds):
    for what in ("S, build", "S, build after a change", "S, all its laws once", "Rust, rustc -O", "Rust, cargo build --release", "Rust, cargo build", "Rust, cargo check"):
        with tempfile.TemporaryDirectory() as d:
            if what[0] == "S":
                for f in (HERE / "std").glob("*.lsrr"): shutil.copy(f, d)
                if "change" in what:
                    run([sys.executable, "-B", tool, "build", "json.lsrr", "-o", "json.dylib"], d)
                    w = Path(d, "write.lsrr"); old = w.read_text(); new = re.sub(r"add\('(.)'\)", "add('~')", old, count=1); assert new != old; w.write_text(new)
                got = run([sys.executable, "-B", tool, "build", "json.lsrr", "-o", "json.dylib"] if "build" in what else [sys.executable, "-B", tool, "ask", "laws.lsrr", "--seconds", "0.01"], d)
            else:
                for f in (HERE / "rust_tuned").glob("*.rs"): shutil.copy(f, d)
                Path(d, "Cargo.toml").write_text(CARGO)
                got = run(["rustc", "--edition", "2024", "-C", "opt-level=3", "-C", "codegen-units=1", "-C", "lto=fat", "-C", "panic=abort", "--crate-type", "cdylib", "-A", "warnings", "-o", "r.dylib", "lib.rs"] if "rustc" in what else
                          ["cargo", *what.split("cargo ")[1].split(), "--offline"], d)
            R.setdefault(what, []).append(got)
print(f"{'':30} {'seconds':>8} {'processor':>9} {'on disk':>9}")
for k, x in R.items(): print(f"{k:30} {st.median(a for a, _, _ in x):8.2f} {st.median(b for _, b, _ in x):9.2f} {st.median(c for *_, c in x) / 1e6:7.2f} MB")
def read(d, ending, but=()):
    text = "\n".join(p.read_text() for p in sorted((HERE / d).glob("*" + ending)) if p.name not in but)
    lines = [re.sub(r"\s*//.*", "", l) if not re.search(r"[\"'].*//", l) else l for l in text.split("\n")]
    lines = [l for l in lines if l.strip()]
    facts = [l for l in lines if re.match(r"\s*(needs|gives|keep|each)\b", l)] if ending == ".lsrr" else []
    code = [l for l in lines if l not in facts]
    words = lambda ls: len(re.findall(r"\w+|[^\w\s]", "\n".join(ls)))
    return len(code), words(code), len(facts), words(facts), len("\n".join(code))
for d, e, but in (("s", ".lsrr", ["laws.lsrr"]), ("tuned", ".lsrr", ["laws.lsrr"]), ("std", ".lsrr", ["laws.lsrr"]), ("rust", ".rs", ["tests.rs"]), ("rust_tuned", ".rs", ["tests.rs"])):
    a, b, c, f, n = read(d, e, but); print(f"{d:12} {a} lines, {b} words and signs, {n} characters of code, and {c} lines, {f} words and signs of facts")
