"""Install the geometry and session adapters in a disposable copy of Exact3."""
from collections import Counter
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess


def overlay(rust, dest, target):
    excludes = shutil.ignore_patterns(".git", "target", "node_modules")

    def ignore(root, names):
        skip = excludes(root, names)
        for name in names:
            if (Path(root) / name).resolve() == target:
                skip.add(name)
        return skip

    shutil.copytree(rust, dest, symlinks=True, ignore=ignore)
    module = Path("engine/core-plan/src/lists/index/geometry.rs")
    original = (rust / module).read_bytes()
    assert original.count(b"#[test]") == 1
    tests = original[original.index(b"#[test]"):]
    (dest / module).write_bytes(Path("oracle/adapter/index.rs").read_bytes() + b"\n" + tests)
    for name in ["sum_tree.rs", "work.rs"]:
        (dest / module.parent / name).unlink()
    from session.oracle.adapter.overlay import install
    install(dest / "engine/core-plan")
    build = dest / "engine/core-plan/build.rs"
    source = build.read_text()
    assert source.count("fn main() {") == 1
    build.write_text(source.replace("fn main() {", '''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("INDEX_ABI"));
    println!("cargo:rustc-link-lib=static=cpindex");
    println!("cargo:rustc-link-search=native={}",env!("SESSION_ABI"));
    println!("cargo:rustc-link-lib=static=session");
    std::fs::copy(concat!(env!("SESSION_ABI"),"/session.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("session.rs")).unwrap();
    println!("cargo:rerun-if-changed={}/libsession.a", env!("SESSION_ABI"));
    std::fs::copy(concat!(env!("INDEX_ABI"),"/idx.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("idx.rs")).unwrap();
    println!("cargo:rerun-if-changed={}/libcpindex.a", env!("INDEX_ABI"));'''))


def integrated(work, rust, target, records):
    dest = work / "overlay"
    overlay(rust, dest, target)
    outcomes = {}
    totals = 0
    for mode, cwd in [("stock", rust), ("overlay", dest)]:
        env = os.environ.copy()
        env["SESSION_ABI"] = str(work / "session_abi")
        env["INDEX_ABI"] = str(work / "abi")
        if mode == "overlay":
            env["CARGO_TARGET_DIR"] = str(target / "cp_integration")
        census = work / (mode + ".tsv")
        env["EXACT_CORE_PLAN_CENSUS_OUTPUT"] = str(census)
        for package in ["exact-core-plan", "exact-core-cost"]:
            cmd = ["cargo", "test", "--offline", "--locked", "--no-fail-fast",
                   "-p", package, "--", "--test-threads=2"]
            log = work / f"{mode}-{package}.log"
            print(mode, package, flush=True)
            with log.open("w") as stream:
                proc = subprocess.run(cmd, cwd=cwd, env=env, stdout=stream, stderr=subprocess.STDOUT)
            output = log.read_text()
            counts = re.findall(r"^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;", output, re.M)
            passed, failed, ignored = (sum(int(v[i]) for v in counts) for i in range(3))
            tests = Counter(re.findall(r"^test (.*?) \.\.\. (ok|FAILED|ignored)", output, re.M))
            entry = dict(command=" ".join(cmd), cwd="$RUST_TREE" if mode == "stock" else "$BUILD/overlay",
                         exit=proc.returncode, passed=passed, failed=failed, ignored=ignored,
                         failures=[name for name, result in tests if result == "FAILED"])
            if package == "exact-core-plan" and census.is_file():
                entry["census_sha256"] = hashlib.sha256(census.read_bytes()).hexdigest()
                for line in output.splitlines():
                    if line.startswith("census differs at line"):
                        entry["diagnostic"] = line
            if mode == "stock":
                outcomes[package] = tests
            else:
                entry["same_outcomes_as_stock"] = tests == outcomes[package]
                if package == "exact-core-plan":
                    stock = work / "stock.tsv"
                    entry["same_census_as_stock"] = (stock.exists() and census.exists()
                                                       and stock.read_bytes() == census.read_bytes())
            print(entry, flush=True)
            records.append(entry)
            if (proc.returncode or failed or not passed or not entry.get("same_outcomes_as_stock", True)
                    or not entry.get("same_census_as_stock", True)):
                totals += 1
                print(output[-1200:], flush=True)
    if totals:
        raise RuntimeError(f"{totals} integration runs failed or diverged. See rung 3.")
