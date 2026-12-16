"""Compile the lane's libraries and replay stock answers in scratch."""
import csv
import design
from production import blob, library
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import struct
import subprocess
import sys

root = Path.cwd()
target_dir = Path(os.environ.get("FORMA_CRATE_TARGET", os.environ["CARGO_TARGET_DIR"])).resolve()
work = target_dir / "forma-check"
rust = Path(os.environ["RUST_TREE"]).resolve()
laser = os.environ["LASER"]
abi = work / "abi"
oracle = root / "oracle"
arms = ["native-o3", "native-asan-ubsan", "pilot"]
identity = json.loads((oracle / "identity.json").read_text())


def compiler_pin():
    for key in ("K_PIN","LASER_PIN","COMPILER_PIN"):
        if os.environ.get(key):
            return os.environ[key]
    if os.environ.get("KPORT"):
        path = Path(os.environ["KPORT"]) / "compiler-pin"
        if path.is_file():
            return path.read_text().strip()
    if tools() == identity["tool_sha256"]:
        return identity["compiler_pin"]
    return "sha256:" + hashlib.sha256(Path(laser).read_bytes()).hexdigest()


def tools():
    return {k: hashlib.sha256(Path(os.environ[k]).read_bytes()).hexdigest()
            for k in ("LASER", "LASER_LEAN_CHECK")}



report = {
    "rust_pin": identity["rust_pin"],
    "compiler_pin": compiler_pin(), "tool_sha256": tools(),
    "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip(),
    "host": platform.platform(), "crate_rung3": False, "failures": [],
    "rung1": {}, "rung2": {}, "wasm32": {}, "rung3": {"suites": {}},
}
stage = report["rung1"]


def run(*args, cwd=root, reject=False, env=None):
    parity = args[:2]==(laser, "test") and "--json" in args
    if parity and "--native-timeout-ms" not in args:
        args = (*args, "--native-timeout-ms", "3600000")
    cmd = shlex.join(list(map(str, args)))
    if env:
        cmd = " ".join(f"{k}={shlex.quote(v)}" for k, v in env.items()) + " " + cmd
    if cwd != root:
        cmd = f"cd {cwd} && " + cmd
    cmd = cmd.replace(sys.executable, "python3").replace(laser, "$LASER").replace(str(target_dir), "$CARGO_TARGET_DIR").replace(str(root), "$FORMA_ROOT")
    stage.setdefault("commands", []).append(cmd)
    p = subprocess.run(args, cwd=cwd, env=dict(os.environ, **(env or {})), text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if bool(p.returncode) != reject:
        raise RuntimeError(f"{cmd} exited {p.returncode}\n{p.stdout}\n{p.stderr}")
    if parity:
        result = json.loads(p.stdout)
        expected = [str(arg) for arg in args[2:] if str(arg).endswith(".lsrk")]
        entries = result["entries"]
        assert result["test_report_version"] == 2 and expected
        assert [e["path"] for e in entries] == expected, (expected, entries)
        assert not result["entry_errors"] and all(e["status"]=="complete" for e in entries), entries
        tests = [t["status"] for e in entries for t in e["tests"]]
        assert all(e["tests"] for e in entries) and set(tests) <= {"passed", "failed"}, entries
        assert result["passed"]==tests.count("passed") and result["failed"]==tests.count("failed")
        assert result["ok"] == (not reject) and p.returncode==int(reject)
    return p.stdout


def write(path, content):
    if not path.exists() or path.read_text() != content:
        path.parent.mkdir(exist_ok=True, parents=True)
        path.write_text(content)


def workspace(name):
    # Contract lowering needs route but does not use route's dev-only engine.
    dst = work / name
    if dst.exists():
        shutil.rmtree(dst)
    shutil.copytree(rust, dst, symlinks=True, ignore=shutil.ignore_patterns(".git", "target"))
    manifest = (rust / "Cargo.toml").read_text()
    members = ["forma", "contract/lower"]
    projected = '[workspace]\nresolver="2"\nmembers=' + json.dumps(members) + "\n"
    for section in ["workspace.package", "profile.release", "profile.release.build-override"]:
        heading = "[" + section + "]"
        projected += heading + manifest.split(heading)[1].split("\n\n")[0] + "\n"
    write(dst / "Cargo.toml", projected)
    seen = set()
    pending = [dst / d for d in members]
    while pending:
        path = pending.pop()
        if path in seen:
            continue
        seen.add(path)
        cargo = path / "Cargo.toml"
        text = cargo.read_text()
        if path.relative_to(dst).as_posix() not in members:
            text = re.sub(r'(?ms)^\[[^\n]*dev-dependencies\].*?(?=^\[|\Z)', '', text)
            write(cargo, text)
        for dep in re.findall(r'^\w[\w-]* *= *\{[^}\n]*path *= *"([^"]+)"', text, re.M):
            pending.append((path / dep).resolve())
    pinned = (rust / "Cargo.lock").read_text()
    lock = (oracle / "Cargo.lock").read_text()
    for package in lock.split("[[package]]")[1:]:
        assert package.split("dependencies =")[0].strip() in pinned, package
    write(dst / "Cargo.lock", lock)
    return dst


def cargo(folder, action, *args, env=None):
    target = target_dir
    if folder.name == "integrated":
        target = target / "integrated"
    return run("cargo", action, "--offline", "--locked", "--release", "--target-dir", target, *args, cwd=folder,
               env={"CARGO_PROFILE_RELEASE_LTO": "off", **(env or {})})


def verify(path, target):
    out = json.loads(run(laser, "verify", path, "--target="+target, "--lean", "--json"))
    assert out["ok"] and out["lean_certify_ok"] and out["verification_mode"] == "lean4"
    a, total = out["lean_approved_sites"], out["lean_total_sites"]
    stage[target] = dict(approved=a, residual=total-a, functions=out["total_fns"])


def build(body):
    src = work / "forma.lsrk"
    write(src, body)
    stage["sha256"] = hashlib.sha256(body.encode()).hexdigest()
    verify(src, "native64")
    output = json.loads(run(laser, "build", src, "--release", "--lean", "--emit-abi", abi,
                            "--static-lib", abi / "libforma.a", "--json"))
    assert output["ok"] and output["verification_mode"] == "lean4"


def native_modules():
    directory = work / "native"
    for source in ["types.lsrk", "vendor/base/text.lsrk", "core/name.lsrk",
                   "core/lex.lsrk", "vendor/base/fields.lsrk", "vendor/base/number.lsrk", "core/budget.lsrk", "oracle/smoke.lsrk"]:
        path = Path(source)
        data = path.read_text()
        # The caller's no_alloc certificate needs the imported guarantee.
        # Ask Lean to check it on the staged module. The vendor stays pinned.
        if path.name == "number.lsrk":
            pos = data.index("\n", data.index("facets no_gc, fuel", data.index("pub fn base_digits")))
            data = data[:pos] + "\n\tcertify no_alloc" + data[pos:]
        write(directory / path.name, data)
    smoke = directory / "smoke.lsrk"
    check = json.loads(run(laser, "check", smoke, "--json"))
    assert check["ok"]
    stage["native_modules"] = check["modules"]
    assert run(laser, "run", smoke, "--entry", "main", "--release").strip() == "0"


def private_inputs(stock):
    src = stock / "forma/src"
    dest = stock / "forma/examples/inputs"
    lib = (src / "lib.rs").read_text()
    diagnostic = lib[lib.index("/// A refusal, at a line"):lib.index("/// The most a diagnostic")]
    write(dest / "diagnostic.rs", "use exact_forma::bounded_words;\n" + diagnostic)
    write(dest / "project.rs", (oracle / "project.rs").read_text())
    write(dest / "fmt_cases.rs", design.cases((stock / "forma/tests/it/fmt.rs").read_text()))
    syntax = (oracle / "syntax.rs").read_text()
    inputs = syntax[syntax.index("fn inputs()"):syntax.index("fn main()")]
    write(dest / "design_inputs.rs", inputs.replace("inputs/fmt_cases.rs", "fmt_cases.rs"))
    budget = (src / "budget.rs").read_text().split("#[cfg(test)]")[1]
    charges = re.findall(r"(?:begin|measured|spend)\((\d+)", budget)
    assert len(charges) == 10
    write(dest / "budget_cases.rs", "["+", ".join(charges)+"]")
    tests = (src / "lex.rs").read_text().split("#[cfg(test)]")[1]
    inputs = re.findall(r'(?:strip_comment|words|unquote|tight_equals)\(("(?:[^"\\]|\\.)*")\)', tests)
    assert len(inputs) == 10
    write(dest / "lex_cases.rs", "BTreeSet::from([" + ",".join(v+".to_string()" for v in inputs) + "])\n")


def vectors(stock):
    private_inputs(stock)
    write(stock / "forma/examples/name.rs", (oracle / "name.rs").read_text())
    raw = cargo(stock, "run", "-p", "exact-forma", "--example", "name")
    assert raw and raw == (oracle / "name.txt").read_text(), "Rust name fixture drift"
    rows = [bytes.fromhex(s) for s in raw.splitlines()]
    stage["vectors"] = {"names": len(rows)}
    data = b"".join(struct.pack("<I", len(row)-1)+row for row in rows)
    tests = blob("NAMES", data) + (oracle / "name.lsrk").read_text()
    for entry, key in [("selectors", "PICKS"), ("lex", "LEX"), ("budget", "WORK"), ("conditions", "CONDS")]:
        write(stock / f"forma/examples/{entry}.rs", (oracle / f"{entry}.rs").read_text())
        raw = cargo(stock, "run", "-p", "exact-forma", "--example", entry)
        assert raw and raw == (oracle / f"{entry}.txt").read_text(), entry+" drift"
        stage["vectors"][entry] = len(raw.splitlines())
        tests += blob(key, bytes.fromhex(raw)) + (oracle / f"{entry}.lsrk").read_text()
    for entry, key, reader in [("syntax", "DESIGN", "forma_read_design"), ("fmt", "LAYOUT", "forma_read_layout")]:
        write(stock / f"forma/examples/{entry}.rs", (oracle / f"{entry}.rs").read_text())
        raw = cargo(stock, "run", "-p", "exact-forma", "--example", entry)
        assert raw and raw == (oracle / f"{entry}.txt").read_text(), entry+" drift"
        stage["vectors"][entry] = len(raw.splitlines())
        tests += (oracle / f"{entry}.lsrk").read_text() + design.chunks(raw, key, reader, blob)
    return tests


def replay(body, tests):
    src = work / "replay.lsrk"
    write(src, body+tests)
    result = json.loads(run(laser, "test", src, "--json"))
    assert result["ok"] and result["arms"] == arms and result["passed"] > 0
    stage.update(arms=arms, passed=result["passed"], refused=[])
    import faults
    with open(oracle / "mutations.tsv") as handle:
        rows = list(csv.reader(handle, delimiter="\t"))
    assert rows and len({row[1] for row in rows}) == len(rows)
    split = tests.index("fn forma_read_design")
    fmt = tests.index("fn forma_read_layout")
    suites = {"base": tests[:split], "grammar": tests[split:fmt], "fmt": tests[fmt:]}
    def part(module):
        return re.sub(r"(?m)^from .*\n", "", Path(f"core/{module}.lsrk").read_text())
    # Keep constants and the depth-limit mutant in literal, isolated programs.
    isolated = {"selector_limit", "import_limit", "reimport_limit", "nested_limit"}
    for name, suite in suites.items():
        batch = [r for r in rows if (r[0] if r[0] in ("grammar", "fmt") else "base") == name]
        separate = isolated.intersection(r[1] for r in batch)
        expected = len(re.findall(r"(?m)^pub fn test_forma_", suite))
        faults.exercise(sys.modules[__name__], body, suite, expected, batch, separate, part, name)
    assert len(stage["refused"]) == len(rows)


def wasm(opt_size=False):
    # Later group writers may call the shared runner directly. All
    # joins containing the folding libm closure require the same
    # Binaryen size pipeline as folding itself.
    opt_size = opt_size or "pub fn forma_ratio(" in (work / "forma.lsrk").read_text()
    options = ['--wasm-opt-size'] if opt_size else []
    verify(work / "forma.lsrk", "wasm32")
    for name in ["forma", "replay"]:
        dest = work / (name + ".wasm")
        data = json.loads(run(laser, "build", work / (name + ".lsrk"), "--release", "--lean",
                              "--target=wasm32", *options, "--wasm-ld-arg", "-zstack-size=1048576", "-o", dest, "--json"))
        assert data["ok"]
        stage[name+"_bytes"] = data["wasm_bytes"]
    stage["tests"] = json.loads(run("node", oracle / "wasm.mjs", work / "replay.wasm"))
    assert len(stage["tests"]) == report["rung2"]["passed"]


def stress(stock):
    """Probe the native ABI on seeded edits in addition to three-arm replay."""
    examples = stock / "forma/examples"
    serializer = (oracle / "syntax.rs").read_text().split("fn inputs()")[0]
    body = serializer + (oracle / "stress.rs").read_text()
    source = examples / "fuzz_grammar.rs"
    write(source, body)
    write(examples / "bindings/forma.rs", (abi / "forma.rs").read_text())
    try:
        cargo(stock, "rustc", "-p", "exact-forma", "--example", "fuzz_grammar",
                   "--", "-Lnative="+str(abi), "-lstatic=forma")
        log = run(target_dir/"release/examples/fuzz_grammar")
        write(work / "grammar-stress.log", log)
        matched = re.fullmatch(r"(\d+) comparisons, (\d+) failures", log.strip())
        assert matched and int(matched[1]) >= 2_000_000 and int(matched[2]) == 0, log
        comparisons = int(matched[1])
        stage["stress"] = {"seed": 1773, "inputs": comparisons // 2, "comparisons": comparisons, "failures": int(matched[2])}
    finally:
        source.unlink()


def benchmark(stock):
    examples = stock / "forma/examples"
    for file in ["bench.rs", "name.txt"]:
        write(examples / file, (oracle / file).read_text())
    write(examples / "bindings/forma.rs", (abi / "forma.rs").read_text())
    cargo(stock, "rustc", "-p", "exact-forma", "--example", "bench", "--",
          "-Lnative="+str(abi), "-lstatic=forma")
    binary = target_dir / "release/examples/bench"
    samples = []
    check = None
    for n in range(9):
        order = ["stock", "k", "control"]
        order = order[n % 3:] + order[:n % 3]
        if n % 2:
            order.reverse()
        sample = {}
        for key in order:
            cmd = ["/usr/bin/time", "-l" if sys.platform == "darwin" else "-v", str(binary), key]
            stage["commands"].append(shlex.join(cmd).replace(str(target_dir), "$CARGO_TARGET_DIR"))
            p = subprocess.run(cmd, capture_output=True, text=True, check=True, env=dict(os.environ, LC_ALL="C"))
            ns, count, digest = map(int, p.stdout.split())
            if check is None:
                check = count, digest
            assert check == (count, digest)
            if sys.platform == "darwin":
                rss = int(re.search(r"(\d+)\s+maximum resident set size", p.stderr)[1])
            else:
                rss = 1024 * int(re.search(r"Maximum resident set size \(kbytes\):\s*(\d+)", p.stderr)[1])
            sample[key] = {"ns": ns, "rss_bytes": rss}
        samples.append(sample)
        print(json.dumps(sample), flush=True)
    stage.update(workload="corpus_names", samples=samples, operations=count, checksum=digest)


def suites(folder, env=None):
    counts = {}
    for package in ["exact-forma", "contract-lower"]:
        log = cargo(folder, "test", "--no-fail-fast", "-p", package, "--", "--test-threads=4", env=env)
        write(work / f"{folder.name}-{package}.log", log)
        groups = re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; .*? (\d+) filtered out", log)
        assert groups and all(f == "0" for _, _, f in groups), log
        counts[package] = dict(passed=sum(int(p) for p, _, _ in groups),
                               ignored=sum(int(i) for _, i, _ in groups))
        assert counts[package]["passed"] >= (279 if package == "exact-forma" else 205)
    stage["suites"][folder.name] = counts
    width = cargo(folder, "test", "-p", "contract-lower", "--test", "operand_limits",
                  "--", "--ignored", "--test-threads=1", env=env)
    write(work / f"{folder.name}-operand-limits.log", width)
    limits = re.findall(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored;", width)
    assert limits == ["3"], width
    stage.setdefault("extra_operand_limits", {})[folder.name] = int(limits[0])
    print(folder.name, counts, "and", limits[0], "full-width operand tests", flush=True)
    return counts


def integrate(stock, adapters=()):
    target = workspace("integrated")
    src = target / "forma/src"
    original = (src / "selectors.rs").read_text()
    limit = re.search(r"FORMA_SELECTORS: u32=(\d+)", Path("core/selectors.lsrk").read_text())[1]
    write(src / "selectors.rs", (oracle / "adapter/selectors.rs").read_text()
          + f"\npub(crate) const SELECTORS: usize = {limit};\n"
          + original[original.index("#[cfg(test)]"):])
    lex = src / "lex.rs"
    code = lex.read_text()
    write(lex, code[:code.index("/// The source's lines")] + (oracle / "adapter/lex.rs").read_text()
          + "\n" + code[code.index("#[cfg(test)]"):])
    budget = src / "budget.rs"
    ksource = Path("core/budget.lsrk").read_text()
    constants = ""
    for name in ["IMPORT", "REIMPORT"]:
        value = re.search(r"FORMA_"+name+r"_WORK_LIMIT: u64=(\d+)", ksource)[1]
        constants += f"/// Work units for {name}.\npub const {name}: u64 = {value};\n"
    code = budget.read_text()
    write(budget, (oracle / "adapter/budget.rs").read_text() + (oracle / "project.rs").read_text()
          + constants + code[code.index("#[cfg(test)]"):])
    syntax = src / "syntax.rs"
    text = syntax.read_text()
    write(syntax, text[:text.index("impl DialKind {")]
          + text[text.index("/// `accent: color"):text.index("/// Parse a `.forma`")]
          + (oracle / "adapter/syntax.rs").read_text()
          + (oracle / "adapter/conditions.rs").read_text())
    component = src / "component.rs"
    text = component.read_text()
    write(component, "use crate::syntax::At;\n"
          + text[text.index("/// `component MapCard` and its params."):text.index("fn refused(")])
    write(src / "fmt.rs", (oracle / "adapter/fmt.rs").read_text())
    for base in ["forma", "contract/lower"]:
        for path in (rust / base / "tests").rglob("*"):
            if path.is_file():
                assert path.read_bytes() == (target / path.relative_to(rust)).read_bytes()
    bindings = target / "laser-forma"
    write(bindings / "Cargo.toml", '[package]\nname="laser-forma"\nversion="0.1.0"\nedition="2021"\n')
    write(bindings / "src/lib.rs", (abi / "forma.rs").read_text())
    write(bindings / "build.rs", """
fn main() {
    println!("cargo:rustc-link-search=native={}", env!("FORMA_ABI"));
    println!("cargo:rustc-link-lib=static=forma");
    println!("cargo:rerun-if-changed={}/libforma.a", env!("FORMA_ABI"));
}
""")
    manifest = target / "forma/Cargo.toml"
    write(manifest, manifest.read_text().replace("[dependencies]",
          '[dependencies]\nlaser-forma = { path = "../laser-forma" }'))
    lock = target / "Cargo.lock"
    sections = lock.read_text().split("[[package]]")
    packages = sections[1:]
    for i, package in enumerate(packages):
        if package.startswith('\nname = "exact-forma"'):
            packages[i] = package.replace(' "libc",', ' "laser-forma",\n "libc",')
    packages.append('\nname = "laser-forma"\nversion = "0.1.0"\n\n')
    write(lock, "[[package]]".join([sections[0]]+sorted(packages)).rstrip()+"\n")
    stage["bypassed"] = ["selectors.rs", "lex.rs", "budget.rs", "syntax.rs", "component.rs", "fmt.rs"]
    for group, patch in adapters:
        stage["bypassed"].extend(patch(sys.modules[__name__],src,group))
    original_counts = suites(stock)
    integrated_counts = suites(target, dict(FORMA_ABI=str(abi)))
    assert original_counts == integrated_counts


def main():
    global stage
    work.mkdir(exist_ok=True, parents=True)
    abi.mkdir(exist_ok=True)
    for source, sha in identity["source_sha256"].items():
        assert hashlib.sha256((rust / source).read_bytes()).hexdigest() == sha, source
    stock = workspace("stock")
    native_modules()
    body = library()
    build(body)
    if sys.argv[1:] == ["bench"]:
        stage = report["bench"] = {}
        benchmark(stock)
        return
    assert not sys.argv[1:]
    stage = report["rung2"]
    replay(body, vectors(stock))
    stage = report["wasm32"]
    wasm()
    stage = report["rung3"]
    integrate(stock)
    stress(stock)


if __name__ == "__main__":
    try:
        main()
        assert report["compiler_pin"] == compiler_pin() and report["tool_sha256"] == tools(), "compiler changed during check"
    except Exception as e:
        report["failures"].append(str(e))
        raise
    finally:
        print(json.dumps({k: v for k, v in report["rung2"].items() if k != "commands"}))
        write(root / ("baseline.json" if sys.argv[1:] == ["bench"] else "evidence.json"), json.dumps(report, indent=2)+"\n")
