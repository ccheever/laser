"""Run the same checks in a fresh private overlay or replay only committed K."""
import csv
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

sys.dont_write_bytecode = True
from integrate import integrate, requests
from bypass import controls

root = Path.cwd()
oracle = root / "oracle"
env = os.environ
work = Path(env["CARGO_TARGET_DIR"]).resolve() / "origin_development"
work.mkdir(parents=True, exist_ok=True)
if sys.argv[1:] in (["replay"], ["mutant"]):
    # kmutate may run two copies concurrently.
    scratch = tempfile.TemporaryDirectory(dir=work)
    work = Path(scratch.name)
# Keep the caller's short socket directory separate from build artifacts.
env.setdefault("EOD_SESSION_TMP", tempfile.gettempdir())
env.update(TMPDIR=str(work), EOD_ABI=str(work), CARGO_NET_OFFLINE="true",
           CARGO_PROFILE_DEV_DEBUG="0", CARGO_PROFILE_TEST_DEBUG="0")
tree = work / "tree"
crate = tree / "engine/origin/development"
package = "exact-engine-origin-development"
laser = env["LASER"]
mode = sys.argv[1:]
evidence = dict(host=platform.platform(), compiler_pin=env["K_PIN"], rungs={})


def run(*args, cwd=work, reject=False, capture_status=False):
    label = " ".join(map(str, args)).replace(laser, "$LASER").replace(str(work), "$WORK").replace(str(root), ".")
    print(label, flush=True)
    result = subprocess.run(args, cwd=cwd, text=True, capture_output=True)
    log = result.stdout + result.stderr
    (work / "last.log").write_text(log)
    if capture_status:
        return result.returncode, log
    if reject:
        if result.returncode and '"failed"' in result.stdout:
            report = json.loads(result.stdout)
            if report["failed"] and len(report["arms"]) == 3:
                return report
        sys.exit("mutation survived or did not execute\n" + log[-1500:])
    if result.returncode:
        sys.exit(log[-4000:])
    return result.stdout


def prepare_wasm():
    # Debian clang searches for wasm-ld-N. Rust ships lld with an unversioned driver.
    major = re.search(r"clang version (\d+)", run("clang", "--version"))[1]
    linker = "wasm-ld-" + major
    if not shutil.which(linker):
        tools = work / "link"
        tools.mkdir(exist_ok=True)
        shipped = Path(run("rustc", "--print", "target-libdir").strip()).parent / "bin/gcc-ld/wasm-ld"
        for name in (linker, "wasm-ld"):
            link = tools / name
            link.unlink(missing_ok=True)
            link.symlink_to(shutil.which("wasm-ld") or shipped)
        env["PATH"] = str(tools) + os.pathsep + env["PATH"]


def build():
    prepare_wasm()
    src = "development.lsrk"
    (work / src).write_text(source())
    results = {}
    for target in ("native64", "wasm32"):
        flags = ["--target=" + target, "--lean"]
        v = json.loads(run(laser, "verify", src, *flags, "--json"))
        assert v["ok"] and v["lean_certify_ok"]
        n = v["lean_approved_sites"]
        options = (["--emit-abi", ".", "--static-lib", "libeod.a"]
                   if target == "native64" else ["-o", "development.wasm"])
        run(laser, "build", src, *flags, "--release", *options)
        results[target] = dict(approved=n, residual=v["lean_total_sites"]-n,
                               commands=["laser verify development.lsrk " + " ".join(flags) + " --json",
                                         "laser build development.lsrk " + " ".join(flags + ["--release"] + options)])
    evidence["rungs"][1] = results


def part(item):
    path, _, function = item.partition(":")
    text = (root / path).read_text()
    if function:
        # Import just the default, without API's unrelated codec dependencies.
        text, = [b for b in text.split("\n\n") if b.startswith("fn " + function + "(")]
    return text


def source():
    return "\n".join(map(part, (root / "order").read_text().split()))


def discover():
    result = {}

    def key(row):
        return tuple(row[k] for k in ("file", "line", "was", "became"))
    with (root / "mutation-survivors.tsv").open() as f:
        reasons = {key(r): r["reason"] for r in csv.DictReader(f, delimiter="\t")}
    assert all(reasons.values())
    survivors = []
    for item in (root / "order").read_text().split():
        path, _, function = item.partition(":")
        if path.endswith("types.lsrk"):
            assert not re.search(r"^(?:pub )?fn ", part(item), re.M)
            continue
        directory = root
        if function:
            # Seed only the imported code. Hand edits cover the f32 literals.
            directory = work / "import"
            if directory.exists():
                shutil.rmtree(directory)
            shutil.copytree(root, directory)
            (directory / path).write_text(part(item) + "\n")
        output = work / (Path(path).stem + ".tsv")
        output.unlink(missing_ok=True)
        cmd = ["kmutate", path, "--root", ".", "--max", "1000", "--jobs", "2",
               "--run", "./check.sh mutant", "--out", output]
        status, log = run(*cmd, cwd=directory, capture_status=True)
        print(log, flush=True)
        with output.open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert (rows or function) and all(row["result"] in ("refused", "SURVIVED") for row in rows), output
        same = [key(r) for r in rows if r["result"] == "SURVIVED"]
        assert status == int(bool(same)) and f"{len(rows)} possible faults" in log
        survivors.extend(same)
        result[item] = dict(command=" ".join(map(str, cmd[:-1])) + " $WORK/" + output.name,
                            refused=len(rows)-len(same), survived=same)
    assert sorted(survivors) == sorted(reasons), survivors
    return result


def sweep():
    requests(work, source())
    flags = ["--edition=2021", "-C", "opt-level=3", "-L", ".", "-l", "static=eod", "-o", "sweep"]
    run("rustc", oracle / "sweep.rs", *flags)
    seed, equal, changed, multi = map(int, run("./sweep").split())
    assert equal + changed >= 1_000_000 and equal and changed and multi
    return dict(commands=["rustc oracle/sweep.rs " + " ".join(flags), "./sweep"],
                seed=seed, equal=equal, changed=changed, multi_window_matches=multi,
                pairs_per_entry=equal + changed)


def setup():
    ref = Path(env["RUST_TREE"]).resolve()
    version = run("rustc", "--version").strip()
    pin = re.search(r'channel\s*=\s*"([^"]+)"', (ref / "rust-toolchain.toml").read_text())[1]
    assert pin == version.split()[1]
    evidence.update(rustc=version, rust_pin=env["EXACT3_PIN"])
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(ref, tree, symlinks=True, ignore=shutil.ignore_patterns(".git", "target"))
    tests = (crate / "tests/compiled.rs").read_text()
    examples = crate / "examples"
    examples.mkdir()
    fixtures = [re.search(r'const ' + name + r': .*?"#;', tests, re.S)[0]
                for name in ("NOTES", "PRODUCTS", "PAGED")]
    fixtures.append(tests[tests.index("struct Fixed;"):tests.index("#[test]")])
    (examples / "fixtures.inc").write_text("\n".join(fixtures))
    shutil.copy(oracle / "vectors.rs", examples / "eod.rs")


cargo = ["cargo", "run", "--offline", "--locked", "-p", package, "--example", "eod"]


def replay(data):
    tests = []
    blobs = {}
    def literal(value):
        if value not in blobs:
            blobs[value] = "EOD_BYTES_" + str(len(blobs))
        return blobs[value]
    def test(name, expr):
        tests.append(f"@export_abi\npub fn test_eod_{name}() -> bool:\n\treturn {expr}\n")

    for row in data.splitlines():
        fields = row.split("\t")
        kind = fields[0]
        if fields[:2] == ["answer", "changed"]:
            message = json.loads(fields[2][4:-1])
            test("diagnostic", f"eod_output(request: 21, value: {literal(message.encode().hex())})")
        elif kind == "pair":
            _, name, a, b, ok = fields
            args = f"running: {literal(a)}, again: {literal(b)}"
            if name in ("notes", "served", "changed"):
                test(name, f"eod_recompile({args}, expected: {0 if ok == 'true' else 21})")
            else:
                test(name, f"eod_compare({args})=={ok}")
        elif kind == "session":
            _, built, session, result = fields
            ok = str(result == "Ok(())").lower()
            test("session_" + built, f"eo_matches(session: {session}, built: {built})=={ok}")
        elif kind == "viewport":
            _, w, h, font = fields
            test("viewport", f"eod_expected_viewport(width: {w}, height: {h}, font: {font})")
        elif kind == "failure":
            _, name, phase, _ = fields
            test(name, f"eod_trace_next(request: {phase}, ok: false)==1")
        elif kind == "invalid":
            test("truncated", "eod_open_next(request: eod_compiled(), ok: false, accounts: false)==1")
        elif kind == "open":
            _, name, entry, session, facts, selected, accounts, result = fields
            authored = str(entry == "test").lower()
            start = {"compiled": "eod_compiled()", "selected": "eod_compiled_selected()",
                     "normal": "eod_compiled_with_application(false)",
                     "test": "eod_compiled_with_application(true)"}[entry]
            ctor = 11 + 2 * (entry == "test") + (accounts == "true")
            ok = result == f"Ok({session})"
            assert ok or (session == "0" and result.startswith("Err("))
            test("open_" + name,
                 f"eo_select(facts: {facts}, links: eo_for_admitted_plan({facts}))=={selected} and "
                 f"eod_requests(entry: {start}, authored: {authored}, accounts: {accounts}, "
                 f"expected: {ctor}, accepted: {str(ok).lower()})")
        else:
            # Opaque dependency outputs are compared verbatim by the linked oracle.
            assert kind in ("scene", "answer", "pages")
    constants = []
    for value, key in blobs.items():
        raw = "".join(f"\\x{b:02x}" for b in bytes.fromhex(value))
        constants.append(f'const {key}: Slice[u8]=b"{raw}"')
    return "\n".join(constants + tests)


def check_vectors():
    expected = (oracle / "vectors.tsv").read_text()
    src = source() + "\n" + (oracle / "origin.lsrk").read_text() + "\n" + (oracle / "protocol.lsrk").read_text() + "\n" + replay(expected)
    (work / "replay.lsrk").write_text(src)
    if mode == ["mutant"]:
        prepare_wasm()
        run(laser, "build", "replay.lsrk", "--target=wasm32", "--dev", "--lean", "-o", "mutant.wasm")
        assert int(run("node", oracle / "wasm.js", "mutant.wasm")) == src.count("fn test_eod_")
        return
    args = ["--target=native64", "--json"]
    v = json.loads(run(laser, "test", "replay.lsrk", *args))
    assert v["ok"] and v["passed"] == src.count("fn test_eod_") and len(v["arms"]) == 3
    if mode == ["replay"]:
        return
    run(laser, "build", "replay.lsrk", "--target=wasm32", "--release", "--lean", "-o", "replay.wasm")
    wasm = int(run("node", oracle / "wasm.js", "replay.wasm"))
    assert wasm == v["passed"]
    mutations = {}
    for row in (oracle / "mutations.tsv").read_text().splitlines():
        name, old, new = row.split("\t")
        old, new = [s.replace(r'\n', '\n').replace(r'\t', '\t') for s in (old, new)]
        assert source().count(old) == 1, name
        (work / "mutant.lsrk").write_text(src.replace(old, new, 1))
        result = run(laser, "test", "mutant.lsrk", *args, reject=True)
        assert result["passed"] + result["failed"] == v["passed"]
        mutations[name] = result["failed"]
    evidence["rungs"][2] = dict(commands=[" ".join(cargo), "laser test replay.lsrk --target=native64 --json",
                                         "laser build replay.lsrk --target=wasm32 --release --lean -o replay.wasm",
                                         "node oracle/wasm.js replay.wasm", "laser test mutant.lsrk --target=native64 --json"],
                                tests=v["passed"], arms=v["arms"], wasm=wasm, failed_tests_by_mutation=mutations)


if mode in (["replay"], ["mutant"]):
    check_vectors()
elif mode == ["discover"]:
    print(discover())
elif mode == ["sweep"]:
    build()
    print(sweep())
elif mode == ["bench"]:
    build()
    subprocess.run([sys.executable, oracle / "bench.py"], check=True)
elif mode == ["build"]:
    build()
elif mode in ([], ["record"]):
    build()
    if not mode:
        check_vectors()
        evidence["rungs"][2]["generated_comparisons"] = sweep()
        evidence["rungs"][2]["kmutate"] = discover()
    setup()
    data = run(*cargo, cwd=tree)
    (work / "vectors.tsv").write_text(data)
    if not mode:
        assert data == (oracle / "vectors.tsv").read_text(), "stock oracle differs from committed vectors"
        evidence["rungs"][2]["oracle_rows"] = len(data.splitlines())
        evidence.update(source_sha256=hashlib.sha256(source().encode()).hexdigest(),
                        vectors_sha256=hashlib.sha256(data.encode()).hexdigest())
        (work / "differential.json").write_text(json.dumps(evidence, indent=2) + "\n")
        results = integrate(work, tree, crate, oracle, source(), cargo, data, run)
        results["controls"] = controls(work, tree, run, cargo, source(), data, oracle)
        passed = results["same_session_results"] and all(results[k]["status"] == 0 for k in ("crate", "dependent", "stock"))
        if passed:
            evidence["rungs"][3] = results
        else:
            evidence["integration_attempt"] = results
        (root / "evidence.json").write_text(json.dumps(evidence, indent=2) + "\n")
        if not passed:
            sys.exit("Rust tests failed. See evidence.json and the stock, crate and dependent logs.")
else:
    sys.exit("usage: check.sh [build|record|replay|discover|sweep|bench]")
