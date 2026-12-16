"""Read the pinned worktree and instrument only a scratch copy."""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

RUST = Path(os.environ.get("RUST_TREE", "rust")).resolve()
FLEX = RUST / "layout/flex"
OUT = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "layout-flex"
HERE = Path(__file__).resolve().parents[1]
LASER = os.environ["LASER"]
OUT.mkdir(exist_ok=True, parents=True)
os.environ["TMPDIR"] = str(OUT)
os.chdir(HERE)


def run(*args, cwd=OUT, env=None, log=None, success=True):
    native_test = args[:2] == (LASER, "test")
    if native_test:
        args = (*args, "--native-timeout-ms", "3600000")
    p = subprocess.run(args, cwd=cwd, env={**os.environ, **(env or {})},
                       text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if log:
        (OUT / log).write_text(p.stdout)
    if success and p.returncode:
        print(p.stdout[-4500:])
        p.check_returncode()
    if native_test:
        # Both positive and deliberately faulty inputs have to complete.
        # An invalidated native run proves nothing about a seeded change.
        report = json.loads(p.stdout)
        paths = [str(a) for a in args[2:] if str(a).endswith(".lsrk")]
        entries = report["entries"]
        assert report["test_report_version"] == 2 and report["entry_errors"] == 0, entries
        assert paths and [entry["path"] for entry in entries] == paths
        assert all(entry["status"] == "complete" and entry["tests"] for entry in entries)
        outcomes = [case["status"] for entry in entries for case in entry["tests"]]
        assert len(outcomes) == report["passed"] + report["failed"]
        assert outcomes.count("passed") == report["passed"] and outcomes.count("failed") == report["failed"]
        assert report["ok"] == (p.returncode == 0) == (report["failed"] == 0)
    return p


# Rewriting identical probe and adapter sources used to invalidate the
# entire block dependency graph on every group check. Preserve timestamps
# only for byte-identical files under the disposable worktree.
_prior = {}


def snapshot(paths):
    for root in paths:
        if not root.exists() or root.is_symlink():
            continue
        for p in root.rglob("*"):
            if p.is_file() and not p.is_symlink():
                _prior[p]=(hashlib.sha256(p.read_bytes()).digest(),p.stat().st_mtime_ns)


def settle():
    identical = {
        p for p, (digest, _) in _prior.items()
        if p.is_file() and not p.is_symlink() and hashlib.sha256(p.read_bytes()).digest() == digest
    }
    # Cargo does not necessarily track the file passed via --extern.
    # If either ABI changed, leave the freshly copied crate root dirty.
    abi_changed = any(p.suffix == ".rlib" and p not in identical for p in _prior)
    for p in _prior.keys() - identical:
        if p.is_file() and not p.is_symlink():
            os.utime(p, None)
    for p in identical:
        if abi_changed and p.parts[-3:] == ("flex", "src", "lib.rs"):
            # copytree preserved the timestamp from the pinned Rust tree.
            # Leaving it unchanged can reuse a binary linked to an old ABI.
            os.utime(p, None)
            continue
        mtime = _prior[p][1]
        os.utime(p, ns=(mtime, mtime))
    _prior.clear()


def mirror(name):
    work = OUT / name
    # Symlink read-only project inputs. Only flex sources and the lock are copies.
    excluded = {"flex", "api"} if name.startswith("geo") else {"flex"}
    if name=="geolayoutref":
        # The flex observer adds a raw PositionedBox projection. Never
        # follow a block symlink left by an earlier version of the probe.
        excluded.add("block")
        block=work/"layout/block"
        if block.is_symlink():
            block.unlink()
    snapshot([work/"layout"/folder for folder in excluded])
    if name=="geolayoutref":
        shutil.copytree(RUST/"layout/block",block,dirs_exist_ok=True)
    for part, skip in [("", {"layout", "target", "Cargo.lock"}), ("layout", excluded)]:
        dst = work / part
        dst.mkdir(exist_ok=True)
        for src in (RUST / part).iterdir():
            if src.name not in skip and not (dst / src.name).is_symlink():
                (dst / src.name).symlink_to(src, target_is_directory=src.is_dir())
    shutil.copyfile(RUST / "Cargo.lock", work / "Cargo.lock")
    shutil.copytree(FLEX, work / "layout/flex", dirs_exist_ok=True)
    return work


def suite(work, package="exact-layout-flex", *, release=True, env=None):
    settle()
    cmd = ["cargo", "test", "--offline", "--locked", "-p", package]
    if work.name in ("geoitemref","geofastref","geomeasureref","geolayoutref","geosupportref","geopatchref","geosimpleref","geoframeref"):
        cmd += ["--jobs","1"]
    if release:
        cmd += ["--release"]
    if package == "exact-layout-flex":
        cmd += ["--", "--include-ignored"]
    label = f"{work.name}-{package}-{'release' if release else 'debug'}"
    env = dict(env or {})
    if work != RUST:
        env["CARGO_TARGET_DIR"] = str(OUT / ("target-" + work.name))
    group = os.environ.get("FX_CHECK_GROUP")
    prefix = group+"-" if work == RUST and group else ""
    # The stock suite starts a nested Cargo and then reads the Wasm
    # example under the common target directory. Hold the lock until
    # Bun has read it. A second build can unlink the file in between.
    if work == RUST and group:
        with (OUT / "stock.lock").open("a") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            p = run(*cmd, cwd=work, env=env, log=prefix+label+".log")
    else:
        p = run(*cmd, cwd=work, env=env, log=prefix+label+".log")
    counts = re.findall(r"test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored", p.stdout)
    assert counts and all(int(x[1]) == 0 for x in counts)
    summary = dict(command=" ".join(cmd), passed=sum(int(x[0]) for x in counts),
                   ignored=sum(int(x[2]) for x in counts), failed=0)
    if release and package=="exact-layout-flex" and work.name.startswith("geo") and work.name.endswith("int"):
        from adapter.skip import reject_skip
        summary["skip_control"] = reject_skip(cmd,work,env,label)
    print(label, summary)
    return summary


def rust_flags():
    build = run("cargo", "build", "--release", "--offline", "--locked",
                "-p", "exact-layout-flex", "--message-format=json", cwd=RUST)
    artifacts = [json.loads(line) for line in build.stdout.splitlines() if line.startswith("{")]
    deps = {a["target"]["name"]: Path(f) for a in artifacts if a["reason"] == "compiler-artifact"
            for f in a["filenames"] if f.endswith(".rlib")}
    return ["--edition=2021", "-Clto=thin", "-Copt-level=3", "-Cpanic=abort", "-Ccodegen-units=1",
            *[f"--extern={d}={deps[d]}" for d in ("exact_layout", "exact_layout_flex", "exact_layout_unit")],
            *sorted({f"-Ldependency={lib.parent}" for lib in deps.values()})]


def tap(path, name, code):
    text = path.read_text()
    start = text.index("{", text.index("fn " + name + "(")) + 1
    path.write_text(text[:start] + '\n#[cfg(not(target_arch="wasm32"))] { ' + code + ' }\n' + text[start:])


def harvest():
    work = mirror("observe")
    src = work / "layout/flex/src"
    with (src / "lib.rs").open("a") as f:
        f.write('\n#[cfg(not(target_arch="wasm32"))] mod trace;\n')
    shutil.copyfile(HERE / "oracle/trace.rs", src / "trace.rs")
    axis = src / "alignment.rs"
    tap(axis, "share_prefix", 'crate::trace::save(&[0, free as u64, index as u64, count as u64, reverse as u64]);')
    shutil.copyfile(HERE / "oracle/packing.rs", src / "packing.rs")
    with (src / "lib.rs").open("a") as f:
        f.write('\n#[cfg(not(target_arch="wasm32"))] mod packing;\n')
    for tag, name, key in [(1,"justify","j"), (2,"lines","a"), (3,"cross_packing","a")]:
        tap(axis, name, f'crate::trace::save(&[{tag}, {key} as u64, 0, 0, reverse as u64]);')
    tap(axis, "before", 'crate::trace::save(&[4,free as u64,index as u64,count as u64,crate::packing::tag(self)]);')
    tap(axis, "static_alignment", 'crate::trace::save(&[5,crate::packing::tag(self),flex_reverse as u64,0,reverse as u64]);')
    tap(axis, "cross_offset", 'crate::trace::save(&[6,free as u64,a as u64,0,reverse as u64]);')
    distribution = src / "distribution.rs"
    tap(distribution, "factor", "crate::trace::save(&[7,v.to_bits() as u64,0,0]);")
    tap(distribution, "next", "crate::trace::save(&[8,self.remaining as u64,weight.to_bits(),through.to_bits()]);")
    tap(distribution, "hypothetical", "crate::trace::save(&[9,self.css.base.raw() as u64,self.css.min.raw() as u64,self.css.max.raw() as u64]);")
    tap(distribution, "step", """
    if self.index == 0 && matches!(self.pass, Pass::Initial) {
        let mut input = vec![10, self.capacity as u64, self.growing as u64];
        for t in items.iter() {
            input.extend([t.css.base.raw() as u64, t.css.min.raw() as u64,
                          t.css.max.raw() as u64, t.css.grow.to_bits() as u64,
                          t.css.shrink.to_bits() as u64, t.through.to_bits()]);
        }
        crate::trace::save(&input);
    }""")
    raw = OUT / "observed.tsv"
    raw.write_text("")
    stats = suite(work, env={"FX_TRACE": str(raw)})
    lines = set(raw.read_text().splitlines())
    inputs = sorted({line.split("\t")[1] for line in lines})
    (OUT / "inputs.txt").write_text("\n".join(inputs) + "\n")
    stats.update(inputs=len(inputs), per_test_unique=len(lines),
                 tests=sorted({line.split("\t")[0] for line in lines}))
    print("observed", len(lines), "distinct per test,", len(inputs), "unique")
    return stats


def compare_suites(evidence):
    # Test inventory depends on target, features and build profile.
    stock = [evidence["stock"], suite(RUST, release=False), suite(RUST, "exact-layout-block")]
    evidence["stock_debug"], evidence["stock_dependent"] = stock[1:]
    actual = evidence["rung3"]["suites"]
    assert len(actual) == len(stock)
    for a,b in zip(actual,stock):
        assert b["passed"]>0
        assert all(a[k]==b[k] for k in ("passed","failed","ignored","command")), (a,b)
    assert not stock[0]["ignored"] and not stock[1]["ignored"]
