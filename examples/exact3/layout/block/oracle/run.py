"""Build standalone K oracles and isolated pinned Cargo workspaces."""
from collections import Counter
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess

import wasm

tmp = Path(os.environ["TMPDIR"]).resolve()
owner = tmp / "owner"
laser = os.environ["LASER"]
commands = []
flags = ["--offline", "--locked"]
units = ["vendor/layout/unit/types.lsrk", "vendor/layout/unit/lib.lsrk"]
base_snapshot = Path("vendor/base/SNAPSHOT").read_text().strip()
length_math = ["vendor/base/"+base_snapshot+"/libm/"+Path(p).name for p in Path("vendor/layout/api/lengths/SOURCES").read_text().splitlines()
               if p.startswith("vendor/base/")]
production = units + ["shared.lsrk", "bands/edges.lsrk", "bands/project.lsrk",
                      "bands/tree.lsrk", "bands/index.lsrk"]


def compiler_pin():
    pin = os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    assert re.fullmatch("[0-9a-f]{40}",pin)
    if "KPORT" in os.environ:
        assert pin==(Path(os.environ["KPORT"])/"compiler-pin").read_text().strip()
    return pin


def run(*args, cwd=None, env=None, fail=False, log=None):
    args = list(map(str, args))
    label = " ".join(args).replace(laser, "laser").replace(str(tmp), "$TMPDIR")
    if env:
        label = " ".join(f'{k}="{v}"' for k, v in env.items()).replace(str(tmp), "$TMPDIR")+" "+label
    if cwd:
        directory = str(cwd).replace(str(tmp), "$TMPDIR")
        label = f'(cd "{directory}" && {label})'
    commands.append(label)
    print(label, flush=True)
    def invoke(timeout):
        return subprocess.run(args, cwd=cwd, env={**os.environ, **(env or {})},
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=timeout)
    # A Node subprocess occasionally stalls during Wasm startup or exit on
    # a busy shared host. A timeout is never evidence of an expected failure.
    limit=15 if args[:2]==["node","oracle/packets.mjs"] else None
    try:
        res=invoke(limit)
    except subprocess.TimeoutExpired:
        print("Packet runner timed out. Repeating the identical command.", flush=True)
        commands.append(label)
        res=invoke(24)
    if log:
        (tmp / log).write_bytes(res.stdout)
    if fail != bool(res.returncode) or (args[:2]==[laser,"test"] and res.returncode!=int(fail)):
        print(res.stdout[-3000:].decode(errors="replace"))
        raise RuntimeError(label)
    return res.stdout


def laser_tests(path, *, cwd=None, fail=False):
    # Each invocation requests one entry. A negative run must reach a
    # failing test. Entry errors and invalidations never count.
    report = json.loads(run(laser, "test", path, "--native-timeout-ms", "3600000",
                            "--json", cwd=cwd, fail=fail))
    assert report["test_report_version"] == 2 and report["entry_errors"] == 0
    assert report["ok"] is (not fail)
    entry, = report["entries"]
    assert entry["path"] == str(path) and entry["status"] == "complete"
    assert entry["error"] is None and entry["tests"]
    counts = Counter(t["status"] for t in entry["tests"])
    assert not set(counts) - {"passed", "failed"}
    assert counts["passed"] == report["passed"] and counts["failed"] == report["failed"]
    assert bool(report["failed"]) == fail
    return report


def join(files):
    text = "".join(line for name in files for line in Path(name).read_text().splitlines(True)
                   if not line.startswith('from "'))
    names = Counter(re.findall(r"^(?:pub )?(?:fn|record|sum|owner|const) +(\w+)", text, re.M))
    assert all(n == 1 for n in names.values())
    return text


def native():
    library = join(production)
    lib = tmp / "library.lsrk"
    lib.write_text(library)
    owner.mkdir(exist_ok=True)
    result = json.loads(run(laser, "build", lib, "--owner", "LbBands", "--release", "--lean",
                            "--emit-abi", owner, "--static-lib", owner/"libblock.a", "--json"))
    assert result["verification_mode"] == "lean4"
    return library, result


def modules():
    # Both edge packing and projection use the same nominal declaration.
    # Unit helpers and their record-valued calls stay together in project.
    d = tmp / "modules"
    d.mkdir(exist_ok=True)
    shutil.copyfile("shared.lsrk", d/"shared.lsrk")
    shutil.copyfile("bands/edges.lsrk", d/"edges.lsrk")
    imports = [s for s in Path("bands/project.lsrk").read_text().splitlines(True)
               if s.startswith('from "')]
    (d/"project.lsrk").write_text("".join(imports) + join(units+["bands/project.lsrk"]))
    r = json.loads(run(laser, "build", "project.lsrk", "--release", "--lean", "--static-lib",
                       tmp/"libproject.a", "--json", cwd=d))
    assert r["ok"] and r["modules"]==3
    return {k: r[k] for k in ("modules","lean_approved","lean_total","checks_emitted")}


def portable_owner(library, execute):
    # The arena implementation is identical to the native owner. Only
    # the byte-slice entry in the replay harness needs an exported ABI.
    replay = Path("oracle/replay.lsrk").read_text()
    assert replay.count("fn lb_batch(")==1
    src = tmp/"portable-owner.lsrk"
    src.write_text(library + replay.replace("fn lb_batch(", "@export_abi\nfn lb_batch("))
    result = {"sha256":hashlib.sha256(src.read_bytes()).hexdigest()}
    for mode in ("release", "forced"):
        args = ["--force-all-checks"] if mode=="forced" else []
        path = tmp/("owner-"+mode+".wasm")
        r = json.loads(run(laser, "build", src, "--target=wasm32", "--release", "--lean",
                           *args, "-o", path, "--json"))
        assert r["ok"]
        result[mode] = {k:r[k] for k in ("lean_approved","lean_total","checks_emitted","wasm_bytes")}
        if execute:
            run("node","oracle/wasm_owner.mjs",path,tmp/"extra.bin",tmp/"stock.bin")
            result[mode]["matched"] = ["fixture and extended","block suite","invalid tag after each batch"]
    return result


def portable(library, execute):
    result = {}
    src = tmp / "portable.lsrk"
    # Keep the real shared record and read-only producer as sibling modules
    # on both WebAssembly builds. Only the owner storage is specialized.
    shutil.copyfile("shared.lsrk",tmp/"shared.lsrk")
    shutil.copyfile("bands/edges.lsrk",tmp/"edges.lsrk")
    declarations = join(["shared.lsrk","bands/edges.lsrk"])
    body = wasm.fixed(library)
    assert body.count(declarations)==1
    imports = 'from "shared.lsrk" import LbBandEdges\nfrom "edges.lsrk" import lb_band_pack\n'
    src.write_text(imports+body.replace(declarations,""))
    for mode in ["release", "forced"]:
        extra = ["--force-all-checks"] if mode=="forced" else []
        path = tmp / (mode + ".wasm")
        r = json.loads(run(laser, "build", src, "--target=wasm32", "--release", "--lean",
                           *extra, "-o", path, "--json"))
        assert r["ok"]
        result[mode] = {k:r[k] for k in ("lean_approved","lean_total","checks_emitted","wasm_bytes")}
        if execute:
            run("node", "oracle/wasm.mjs", path, tmp/"extra.bin", tmp/"stock.bin")
            result[mode]["matched"] = ["fixture and extended", "block suite", "short small buffer", "short tree buffer"]
    if execute:
        # Both exact-fit and one-word-short stores must be distinguished.
        result["mutations"] = {}
        for name, old, new in [
            ("small refused", "p+3>=small.len: return false", "p+3>=small.len: return true"),
            ("small exact", "p+3>=small.len", "p+4>=small.len"),
            ("tree exact", "(nodes.len/10)<used+129", "(nodes.len/10)<=used+129"),
        ]:
            assert src.read_text().count(old)==1
            changed = tmp/"changed.lsrk"
            changed.write_text(src.read_text().replace(old,new))
            out = tmp/"changed.wasm"
            run(laser, "build", changed, "--target=wasm32", "--release", "--lean", "-o", out, "--json")
            log = run("node","oracle/wasm.mjs", out, tmp/"extra.bin", tmp/"stock.bin", fail=True)
            assert b"AssertionError" in log
            result["mutations"][name] = dict(before=old,after=new,refused=True)
    return result


def binding(combined=False):
    # Give Cargo a new path on every change of the generated owner.
    folder = tmp if combined else owner
    name = "combined" if combined else "block"
    rust = tmp/"combined/combined.rs" if combined else owner/"library.rs"
    key = hashlib.sha256((folder/("lib"+name+".a")).read_bytes()+rust.read_bytes())
    path = owner / key.hexdigest()[:16]
    path.mkdir(exist_ok=True)
    run("rustc","--edition=2021","-O","--crate-type","rlib","--crate-name","lb_native",
        rust,"-L","native="+str(folder),"-l","static="+name,"--out-dir",path)
    return path


def workspace(which):
    run("python3", "oracle/workspace.py", which)
    return tmp/which


def reference():
    ref = workspace("reference")
    data = run("cargo", "build", *flags, "--release", "-p", "exact-layout-block", "-p", "exact-layout",
               "--message-format=json-render-diagnostics","--target-dir", tmp/"target-reference", cwd=ref)
    directories = {str(Path(f).parent) for line in data.splitlines() if line.startswith(b'{')
                   for f in json.loads(line).get("filenames",[]) if f.endswith((".rlib",".rmeta"))}
    assert directories
    (tmp/"deps.json").write_text(json.dumps(sorted(directories)))
    run("python3", "oracle/harvest.py")
    data = (tmp / "vectors.txt").read_bytes()
    assert data == Path("oracle/vectors.txt").read_bytes()
    return data


def suite(which, name, link=None, selection=(), expect_failure=False, harness=()):
    path = tmp / which
    env = {}
    if link:
        flags_rust = f"--extern lb_native={link}/liblb_native.rlib -L dependency={link}"
        env = dict(RUSTFLAGS=flags_rust, RUSTDOCFLAGS=flags_rust)
    log = f"{which}-{name}.log"
    data = run("cargo","test", *flags, "--target-dir", tmp/("target-"+which),
               "-p", "exact-layout-"+name, "--no-fail-fast", *selection,
               "--", "--nocapture", "--test-threads=1", *harness, cwd=path, env=env,
               log=log, fail=expect_failure)
    outcomes = re.findall(rb"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored", data)
    assert outcomes
    total = [sum(int(x) for x in group) for group in zip(*outcomes)]
    counts = dict(zip(["passed","failed","ignored"], total))
    assert bool(counts["failed"]) == expect_failure
    counts["calls"] = dict(Counter(x.decode() for x in re.findall(rb"lb-native (\w+)", data)))
    print(name, counts, flush=True)
    return counts, data
