"""Rebuild each test in scratch. Record only completed checks."""
from audit import audit, snapshots
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess as sp
import sys
import tempfile

root = Path(__file__).resolve().parent.parent
os.chdir(root)
bin_dir = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "release"
scratch = bin_dir.parent / "base-check"
scratch.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(prefix="base-proof-", dir=scratch))
os.environ["TMPDIR"] = str(work)
tools = work / "bin"
tools.mkdir()
ar = shutil.which("llvm-ar")
if ar:
    (tools / "ar").symlink_to(ar)
os.environ["PATH"] = f"{tools}:" + os.environ["PATH"]
laser = os.environ["LASER"]
compiler = Path(shutil.which(laser)).resolve()
pin = os.environ.get("K_PIN") or os.environ.get("LASER_PIN")
if not pin:
    sys.exit("Set K_PIN or LASER_PIN to the compiler commit")
if os.environ.get("LASER_PIN",pin)!=pin:
    sys.exit("K_PIN and LASER_PIN disagree")
rustc = sp.check_output(["rustc", "--version"], text=True).strip()
assert rustc.startswith("rustc 1.100.1 "), rustc
commands = []
modules = ["text", "vector", "number", "order", "table", "codec", "json", "digest", "radix", "cursor", "checksum", "pull", "ignore", "merge", "ascii", "narrow", "sizes"]
report = {
    "rust_pin": os.environ.get("EXACT3_PIN"), "nan_comparison": "class",
    "compiler_pin": pin, "compiler_sha256": hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest(),
    "rustc": rustc, "host": platform.platform(),
    "entry": "./check.sh", "setup": commands, "modules": {},
    "rust_files": 0, "rung3": "No assigned Rust crate, test files or dependent",
}
cargo = ["--manifest-path", "oracle/Cargo.toml", "--offline", "--locked", "--release"]


def command(*args, **kw):
    env = kw.get("env", {})
    prefix = "".join(f"{k}={env[k]} " for k in ("BASE_BINDINGS", "BASE_CASES", "BASE_SKIP") if k in env)
    if "BASE_ARENA_HEADER" in env:
        prefix += 'BASE_CLANG="${LASER_WASM_CC:-$(command -v clang)}" '
        prefix += 'BASE_ARENA_HEADER="$WORK/vector/arena.h" LASER_WASM_CC=./oracle/arena_cc.py '
    commands.append((prefix + shlex.join(list(map(str, args)))).replace(str(work), "$WORK")
                    .replace(str(root), ".").replace(str(scratch), "$CARGO_TARGET_DIR/base-check")
                    .replace(str(bin_dir), "$CARGO_TARGET_DIR/release")
                    .replace(laser, "$LASER"))
    p = sp.run(args, text=True, stdout=sp.PIPE, stderr=sp.PIPE if args[:2]==("cargo","metadata") else sp.STDOUT, **kw)
    return p


def missing_crate(message, lock):
    # Keep Cargo's own diagnostic too, including the dependency chain.
    for pattern in (r"no matching package named .([^`']+)", r"failed to download .([^ ]+) v",
                    r"failed to select a version for the requirement .([\w-]+)"):
        hit = re.search(pattern, message)
        if hit:
            name=hit[1]
            version=re.search(r'name = "'+re.escape(name)+r'"\nversion = "([^"]+)"',lock.read_text())
            return name + (" "+version[1] if version else "")
    return None


def run(*args, **kw):
    p = command(*args, **kw)
    if p.returncode:
        diagnostic = p.stdout + (p.stderr or "")
        if args[0]=="cargo":
            stage = args[args.index("--bin")+1] if "--bin" in args else args[1]
            missing = missing_crate(diagnostic,Path("oracle/Cargo.lock"))
            if missing:
                print(f"{stage}: offline registry lacks {missing}",file=sys.stderr)
        raise RuntimeError(diagnostic)
    return p.stdout


def sha(data):
    return hashlib.sha256(data.encode()).hexdigest()


def verify(src, target, d):
    raw = run(laser, "verify", src, "--target="+target, "--lean", "--json")
    (d / (target + ".json")).write_text(raw)
    proof = json.loads(raw)
    assert proof["ok"] and proof["lean_certify_ok"]
    a, n = proof["lean_approved_sites"], proof["lean_total_sites"]
    return dict(approved=a, residual=n-a)


def native(src, d):
    run(laser, "build", src, "--target=native64", "--lean", "--release",
        "--emit-abi", d, "--static-lib", d / "libbase.a")


def differential(name, d, bench=False):
    bindings = d / (name + ".rs")
    entries = re.findall(r"(?m)^pub fn (\w+)\(", Path(name+".lsrk").read_text())
    if not bench:
        # Negative controls only. Return a default value without entering
        # K at one selected binding. Every other binding stays live.
        instrumented = bindings.read_text()
        for entry in entries:
            pattern=r"(?m)^pub fn "+entry+r"\(.*\) -> Result<.*> \{"
            probe = ('\nstatic SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();'
                     '\nif *SKIP.get_or_init(|| std::env::var("BASE_SKIP").as_deref()==Ok("'+entry+'"))'
                     ' { return Ok(Default::default()); }')
            instrumented,n = re.subn(pattern,lambda m:m[0]+probe,instrumented)
            assert n==1,entry
        bindings=d/"negative_controls.rs"
        bindings.write_text(instrumented)
    env = dict(os.environ, BASE_BINDINGS=str(bindings),
               BASE_CASES=str(root / "oracle" / (name + ".rs")))
    env.pop("BASE_BENCH", None)
    env.pop("BASE_SKIP", None)
    if bench:
        env["BASE_BENCH"] = "1"
    run("cargo", "rustc", *cargo, "--bin", "base-oracle", "--", "-Lnative=" + str(d),
        "-lstatic=base", env=env)
    result = run(bin_dir / "base-oracle", env=env)
    print(result, end="", flush=True)
    if not bench:
        rejected=[]
        for entry in entries:
            env["BASE_SKIP"]=entry
            probe=command(bin_dir/"base-oracle",env=env)
            if not probe.returncode or "panicked at" not in probe.stdout:
                raise RuntimeError(f"skipped K entry {entry} was not detected: "+probe.stdout[:500])
            rejected.append(entry)
        report["modules"][name]["rung2"]["skipped_calls_rejected"]=rejected
        print("refused skipped bindings",len(rejected),flush=True)
    return result.splitlines()


def arena_env(d):
    # The stock Wasm build omits Arena. Use the exact declarations from
    # this build's emitted ABI, together with a test-only heap. Nothing
    # in the generated translation unit or the compiler is edited.
    header = (d / "laser_rt.h").read_text()
    start = header.index("typedef void (*LaserDropFn)")
    end = header.index("/* Reset `len = 0`", start)
    runtime = header[start:end]
    heap = Path("oracle/wasm_heap.h").read_text()
    include = d / "arena.h"
    include.write_text(heap + runtime)
    meta = {"runtime_sha256": sha(runtime), "heap_sha256": sha(heap),
            "allocator": "one live 64 KiB block for vector tests only"}
    cc = os.environ.get("LASER_WASM_CC") or shutil.which("clang")
    if not cc:
        sys.exit("Set LASER_WASM_CC to Wasm clang")
    return dict(os.environ, BASE_CLANG=cc, BASE_ARENA_HEADER=str(include),
                LASER_WASM_CC=str(root / "oracle/arena_cc.py")), meta


def check(name):
    global commands
    d = work / name
    d.mkdir(exist_ok=True)
    info = {"rung2": {"commands": []}, "rung1": {"commands": []}}
    report["modules"][name] = info
    commands = info["rung2"]["commands"]
    print(name, flush=True)
    vectors = run(bin_dir / "vectors", name)
    if name == "pull":
        assert run(bin_dir / "vectors", "powers").strip() in Path("pull.lsrk").read_text()
    count = vectors.count("pub fn test_base_replay_")
    assert count > 0
    (d / "vectors.lsrk").write_text(vectors)
    raw = Path(name + ".lsrk").read_text()
    info["source_sha256"] = sha(raw)
    regression = root / "oracle/regressions" / (name + ".lsrk")
    tests = regression.read_text() if regression.exists() else ""
    info["rung2"]["regression_sha256"] = sha(tests)
    # Explicit target selection requires one standalone file. Also test
    # actual import resolution for the JSON entry before joining its bodies.
    deps = ""
    if 'from "fields.lsrk"' in raw:
        fields = Path("fields.lsrk")
        shutil.copy(fields, d)
        info["fields_sha256"] = sha(fields.read_text())
        deps = fields.read_text().replace("pub record ", "record ") + "\n"
    inputs = {"json": ["text", "number", "radix", "pull"],
              "pull": ["text", "radix"], "ignore": ["text", "radix", "pull"], "ascii": ["radix"]}
    if name in inputs:
        for dep in inputs[name]:
            path = Path(dep + ".lsrk")
            shutil.copy(path, d / path.name)
            source = path.read_text()
            if dep == "number":
                # JSON needs only Display. Drop the independent decimal parser
                # in the standalone target unit, after copying the real module.
                source = source[:source.index("fn base_exact(")] + source[source.index("@export_abi\npub fn base_digits("):]
            deps += re.sub(r"(?m)^from .*\n", "", source)
    if name == "ignore":
        vectors = Path("oracle/typed.lsrk").read_text() + "\n" + vectors
        (d / "vectors.lsrk").write_text(vectors)
    if raw.startswith("from "):
        imported = d / "imports.lsrk"
        imported.write_text(raw + "\n" + tests)
        result = json.loads(run(laser, "test", imported, "--json"))
        assert result["ok"] and result["passed"] == tests.count("pub fn test_base_")
        raw = re.sub(r"(?m)^from .*\n", "", raw)
    src = d / (name + ".lsrk")
    def join(body):
        lines = (deps + body + "\n" + tests + "\n" + vectors).splitlines()
        if name == "digest":
            lines = [l.replace("\t", "  ") for l in lines]
        return "\n".join(l for l in lines if l.strip() and not l.lstrip().startswith("//"))+"\n"
    src.write_text(join(raw))
    assert len(src.read_text().splitlines()) <= 1500
    info["joined_audit"] = audit([src])
    assert len(Path(name + ".lsrk").read_text().splitlines()) <= 1500
    target = ["--target=native64"] if name=="sizes" else []
    verdict = json.loads(run(laser, "test", src, *target, "--json"))
    assert verdict["ok"] and verdict["passed"] == count + tests.count("pub fn test_base_")
    assert set(verdict["arms"]) == {"native-o3","native-asan-ubsan","pilot"}
    info["rung2"].update(vectors=count, vectors_sha256=sha(vectors),
        tests=verdict["passed"], arms=verdict["arms"], rejected=[])
    print("three arms", verdict["passed"], "including", count, "vectors", flush=True)
    for line in Path("oracle/mutations.tsv").read_text().splitlines():
        module, old, new, *scope = line.split("\t")
        if module != name:
            continue
        assert old in raw, old
        mutant = d / ("mutation%d.lsrk" % len(info["rung2"]["rejected"]))
        body = raw
        if scope:
            entry, test = scope
            start = raw.index("pub fn " + entry + "(")
            stop = raw.find("\n@export_abi", start)
            if stop == -1:
                stop = len(raw)
            assert raw[start:stop].count(old) == 1
            body = raw[:start] + raw[start:].replace(old, new, 1)
        else:
            body = raw.replace(old, new, 1)
        mutant.write_text(join(body))
        p = command(laser, "test", mutant, *target, "--json")
        if not p.returncode or not json.loads(p.stdout)["failed"]:
            raise RuntimeError(line + "\n" + p.stdout)
        if scope:
            binary = mutant.with_suffix(".wasm")
            run(laser, "build", mutant, "--target=wasm32", "--lean", "--release", "-o", binary)
            fail = command("node", "oracle/wasm.js", binary)
            if not fail.returncode or "Error: laser_" + test + "\n" not in fail.stdout:
                raise RuntimeError(line + "\n" + fail.stdout)
            info["rung2"].setdefault("wasm_rejected", []).append([entry, test, old, new])
            print("refused hosted and Wasm", entry, test, flush=True)
        info["rung2"]["rejected"].append([old, new])
    assert info["rung2"]["rejected"]
    commands = info["rung1"]["commands"]
    info["rung1"]["native64"] = verify(src, "native64", d)
    native(src, d)
    commands = info["rung2"]["commands"]
    info["rung2"]["native_differential"] = differential(name, d)
    commands = info["wasm_commands"] = []
    info["wasm32"] = verify(src, "wasm32", d)
    wasm = command(laser, "build", src, "--target=wasm32", "--lean", "--release",
                   "-o", d / "test.wasm")
    if wasm.returncode:
        (d / "wasm-error").write_text(wasm.stdout)
        if name != "vector" or "undeclared identifier 'LaserArena'" not in wasm.stdout:
            raise RuntimeError(wasm.stdout)
        info["wasm32"]["stock_error"] = wasm.stdout.splitlines()[1]
        env, info["wasm32"]["test_runtime"] = arena_env(d)
        run(laser, "build", src, "--target=wasm32", "--lean", "--release",
            "-o", d / "test.wasm", env=env)
    flags = ["--heap"] if "test_runtime" in info["wasm32"] else []
    result = run("node", "oracle/wasm.js", d / "test.wasm", *flags)
    assert int(result.split()[-1]) == verdict["passed"]
    info["wasm32"]["passed"] = verdict["passed"]
    info["rung"] = 2
    print("Lean", info["rung1"]["native64"], "Wasm", info["wasm32"], flush=True)


def upstream_tests(manifest, required):
    # Use an isolated copy so that even a write to Cargo.lock cannot
    # change the shared registry source. Its dev dependencies are optional
    # for the base replay, which links the unmodified release crate.
    src = work / "serde_json"
    shutil.copytree(manifest.parent, src)
    env = dict(os.environ)
    if "SERDE_TEST_CARGO_HOME" in env:
        env["CARGO_HOME"] = env["SERDE_TEST_CARGO_HOME"]
    suites = ["debug", "map", "regression", "stream", "test"]
    flags = [arg for name in suites for arg in ("--test", name)]
    job = command("cargo", "test", "--manifest-path", src / "Cargo.toml",
                  "--offline", "--locked", *flags, env=env)
    raw = job.stdout
    if job.returncode:
        missing=missing_crate(raw,src/"Cargo.lock")
        if missing:
            reason=f"serde_json upstream offline registry lacks {missing}"
            if not required:
                report["upstream"]={"skipped": suites,"reason":reason}
                print("SKIPPED",*suites,reason,flush=True)
                return
            print(reason,file=sys.stderr)
        raise RuntimeError(raw)
    counts = re.findall(r"test result: ok. (\d+) passed", raw)
    assert len(counts) == len(suites)
    report["upstream"] = dict(zip(suites, map(int, counts)))
    print("upstream", report["upstream"], flush=True)


def bulk(group="bulk"):
    global commands
    commands = []
    d = work / group
    d.mkdir()
    src = d / (group+".lsrk")
    vectors = run(bin_dir / "vectors", group)
    bodies = [Path(name + ".lsrk").read_text()
              for name in (("text", "radix", "pull", "oracle/bulk") if group=="bulk" else ("text","oracle/allchars"))]
    src.write_text(re.sub(r"(?m)^from .*\n", "", "\n".join(bodies)) + "\n" + vectors)
    assert len(src.read_text().splitlines()) <= 1500
    info = {"commands": commands, "source_sha256": sha(src.read_text()),
            "joined_audit": audit([src]), "numeric_cases": 100000,
            "literal_cases": int(run(bin_dir / "vectors", "literal_count"))}
    if group=="allchars":
        del info["numeric_cases"], info["literal_cases"]
        info["scalars"] = (0x110000-2048)
    print(group, flush=True)
    result = json.loads(run(laser, "test", src, "--json"))
    assert result["ok"] and result["passed"] == vectors.count("pub fn test_base_replay_")
    assert set(result["arms"]) == {"native-o3","native-asan-ubsan","pilot"}
    info.update(arms=result["arms"], tests=result["passed"])
    info["native64"] = verify(src, "native64", d)
    info["wasm32"] = verify(src, "wasm32", d)
    run(laser, "build", src, "--target=wasm32", "--lean", "--release", "-o", d / "test.wasm")
    result = run("node", "oracle/wasm.js", d / "test.wasm")
    info["wasm32"]["passed"] = int(result.split()[-1])
    assert info["wasm32"]["passed"] == info["tests"]
    report[group] = info
    print(group, "passed", info["tests"], flush=True)


def session_numbers():
    """Reproduce the session/api report with the published 006 call graph."""
    d = work / "session_numbers"
    d.mkdir()
    print("scratch", d, flush=True)
    inputs = ["fields", "text", "number", "radix", "pull", "json"]
    joined = "\n".join((Path("snapshot/006") / (p+".lsrk")).read_text() for p in inputs)
    src = d / "session_numbers.lsrk"
    src.write_text(re.sub(r"(?m)^from .*\n", "", joined).replace("pub record ", "record "))
    native(src, d)
    vectors = d / "vectors.lsrk"
    env = dict(os.environ, BASE_BINDINGS=str(d / "session_numbers.rs"),
               BASE_CASES=str(root / "oracle/session_numbers.rs"), SESSION_VECTORS=str(vectors))
    run("cargo", "rustc", *cargo, "--bin", "base-oracle", "--", "-Lnative=" + str(d),
        "-lstatic=base", env=env)
    print(run(bin_dir / "base-oracle", env=env), end="", flush=True)
    replay = d / "session_replay.lsrk"
    cases = vectors.read_text()
    replay.write_text(src.read_text() + "\n" + Path("oracle/session_numbers.lsrk").read_text() + cases)
    count = cases.count("pub fn test_base_session_")
    hosted = json.loads(run(laser, "test", replay, "--json"))
    assert hosted["ok"] and hosted["passed"] == count > 0
    assert set(hosted["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    print(hosted, flush=True)
    run(laser, "build", replay, "--target=wasm32", "--lean", "--release", "-o", d / "test.wasm")
    wasm = run("node", "oracle/wasm.js", d / "test.wasm")
    assert int(wasm.split()[-1]) == count
    print(wasm, end="", flush=True)


if sys.argv[1:] == ["session-numbers"]:
    session_numbers()
    sys.exit(0)


if sys.argv[1:] in (["bench"], ["bench-merge"], ["bench-json"]):
    d = scratch / "bench"
    d.mkdir(exist_ok=True)
    name = {"bench": "text", "bench-merge": "merge", "bench-json": "json"}[sys.argv[1]]
    if name=="json":
        metadata = json.loads(run("cargo","metadata",*cargo[:-1],"--format-version","1"))
        package, = [p for p in metadata["packages"] if p["name"]=="serde_json"]
        os.environ["BASE_JSON_TESTS"] = str(Path(package["manifest_path"]).parent / "tests")
        inputs = ["fields", "text", "number", "radix", "pull", "json"]
        joined = "\n".join(Path(p+".lsrk").read_text() for p in inputs)
        (d/"json.lsrk").write_text(re.sub(r"(?m)^from .*\n", "", joined).replace("pub record ", "record "))
        native(d/"json.lsrk", d)
    else:
        native(Path(name+".lsrk"), d)
    differential(name, d, True)
else:
    requested = sys.argv[1:] or modules
    full = requested == modules
    evidence = Path("evidence.json") if full else scratch / "partial.json"
    report["silent_audit"] = snapshots(modules)
    run("cargo", "build", *cargo, "--bin", "vectors")
    metadata = json.loads(run("cargo","metadata",*cargo[:-1],"--format-version","1"))
    package, = [p for p in metadata["packages"] if p["name"]=="serde_json"]
    os.environ["BASE_JSON_TESTS"] = str(Path(package["manifest_path"]).parent / "tests")
    report["serde_json"] = package["version"]
    if sys.argv[1:] == ["upstream"] or full:
        upstream_tests(Path(package["manifest_path"]), not full or "SERDE_TEST_CARGO_HOME" in os.environ)
        if not full:
            evidence.write_text(json.dumps(report, indent=2)+"\n")
            sys.exit(0)
    if full:
        run("cargo", "build", *cargo, "--bin", "forms")
        report["derive"] = run(bin_dir / "forms").strip()
        print(report["derive"],flush=True)
        run("rustc", "--edition=2024", "-O", "oracle/unicode.rs", "-o", work / "unicode")
        assert run(work / "unicode") in Path("text.lsrk").read_text()
        report["case_tables_verified"] = 4
    print("scratch", work, flush=True)
    for name in requested:
        if name not in modules+["bulk","allchars"]: sys.exit("Unknown suite "+name)
        if name in ("bulk","allchars"):
            bulk(name)
        else:
            check(name)
    if full:
        bulk()
        bulk("allchars")
        commands = report["consumer_commands"] = []
        client = work / "client"
        client.mkdir()
        shutil.copy("fields.lsrk", client)
        for name in modules:
            shutil.copy(name + ".lsrk", client)
        shutil.copy("oracle/imports.lsrk", client)
        result = json.loads(run(laser, "test", client / "imports.lsrk", "--json"))
        assert result["passed"] == 1 and result["ok"]
        report["consumer"] = {"passed": result["passed"], "arms": result["arms"]}
        print("consumer passed", flush=True)

    evidence.write_text(json.dumps(report, indent=2)+"\n")
