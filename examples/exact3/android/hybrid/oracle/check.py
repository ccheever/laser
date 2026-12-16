"""Reproduce the hybrid lead differential outside either source tree."""
import csv
import fcntl
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import combined
import integration
import sweep
import mutations

ROOT = Path.cwd()
WORK = Path(os.environ["TMPDIR"])
LASER = os.environ["LASER"]
LOG = []


def run(cmd, cwd=WORK, **kw):
    show = " ".join(map(str, cmd))
    for src,var in ((WORK,"$WORK"),(ROOT,"$ROOT"),(LASER,"$LASER"),
                    (os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")):
        show=show.replace(str(src),var).replace(str(Path(src).resolve()),var)
    print("+", show, flush=True)
    LOG.append(show)
    p = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, **kw)
    if p.returncode:
        print(p.stdout, file=sys.stderr)
        raise SystemExit(p.returncode)
    return p.stdout


def assignments():
    source = Path(os.environ["RUST_TREE"])
    files = {str(p.relative_to(source)): len(p.read_text().splitlines())
             for p in (source / "android/hybrid").rglob("*.rs")}
    groups = {}
    seen = set()
    with (ROOT / "GROUPS.tsv").open() as fp:
        for row in csv.DictReader(fp, delimiter="\t"):
            needs = row["needs"]
            assert needs == "-" or set(needs.split(",")) <= groups.keys()
            names = row["paths"].split(",")
            assert len(set(names)) == len(names) and not seen.intersection(names)
            assert row["group"] not in groups
            groups[row["group"]] = names
            seen.update(names)
    assert seen == files.keys()
    counts = {}
    totals = {}
    landed = combined.groups()
    expected = {ROOT / group / "coverage.csv" for group in landed}
    actual = set(ROOT.glob("*/coverage.csv"))
    if (ROOT / "coverage.csv").is_file():
        actual.add(ROOT / "coverage.csv")
    assert expected == actual, expected.symmetric_difference(actual)
    for group in landed:
        folder = ROOT / group
        with (folder / "coverage.csv").open() as fp:
            owned = list(csv.DictReader(fp))
        assert sorted(row["rust_path"] for row in owned) == sorted(groups[group]), group
        for row in owned:
            n = files[row["rust_path"]]
            assert n == int(row["rust_lines"]), row["rust_path"]
            assert row["kind"] in ("src", "test")
            assert row["status"] in ("untouched", "partial", "adapter", "complete", "replayed")
            paths = row["k_paths"].split()
            assert all((folder / path).is_file() for path in paths), paths
            rung = int(row["rung"])
            assert 0 <= rung <= 4 and (not rung or paths), row
            item = totals.setdefault(rung, dict(src=0, test=0, lines=0))
            item[row["kind"]] += 1
            item["lines"] += n
        counts[group] = len(owned)
    return dict(groups=len(groups), files=len(seen), lines=sum(files.values()),
                coverage_rows=counts, by_rung=totals, lead_files=counts["lead"],
                lead_lines=sum(files[name] for name in groups["lead"]))



_lease = None


def release_workspace():
    # The remaining mutation checks read only the group's own K output.
    global _lease
    if _lease is not None:
        _lease.close()
        _lease=None


def workspace():
    # Cargo can drop its build lock before rustdoc reads the dependency
    # artifacts. Keep one stable path and one writer until the process
    # has finished all tests, including any subsequent adapter rebuild.
    global _lease
    shared = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "android_hybrid"
    shared.mkdir(parents=True, exist_ok=True)
    if _lease is None:
        _lease = (shared / "oracle.lock").open("a")
        fcntl.flock(_lease, fcntl.LOCK_EX)
    # Keep paths seen by env! and include_str! identical relative to the workspace.
    source = Path(os.environ["RUST_TREE"]).resolve()
    tree = shared / "stock"
    if tree.exists():
        shutil.rmtree(tree)
    tree.mkdir()
    for parent in (Path("."), Path("android")):
        for path in (source / parent).iterdir():
            if path.name in (".git", "target", "android", "hybrid"):
                continue
            (tree / parent / path.name).symlink_to(path)
        if parent == Path("."):
            (tree / "android").mkdir()
    pkg = tree / "android/hybrid"
    shutil.copytree(source / "android/hybrid", pkg)
    assert not (pkg / "build.rs").exists()
    shutil.copyfile(ROOT / "oracle/adapter/build.rs", pkg / "build.rs")
    (pkg / "examples").mkdir(exist_ok=True)
    shutil.copyfile(ROOT / "oracle/harvest.rs", pkg / "examples/harvest.rs")
    return tree


FLAGS = "--cfg exact_android_canvas --cfg exact_native --cfg exact_scene_admission --cfg exact_typography --cfg exact_canvas_images --cfg exact_vectors --cfg exact_vector_images --cfg exact_video --cfg exact_transforms --cfg exact_hrefs --cfg exact_dynamic_colours --cfg exact_dialogs"
FEATURES = ["--features", "ibex-carrier,inline-text,app-modules"]


def harvest():
    tree = workspace()
    flags = dict(os.environ, RUSTFLAGS=FLAGS)
    out = run(["cargo", "run", "--profile", "test", "--offline", "--locked", "-p",
               "exact-android", *FEATURES, "--example", "harvest"], tree, env=flags)
    (WORK / "actual.txt").write_text(out)
    return out


def compare(tree, mode):
    example = "android/hybrid/examples/compare.rs"
    shutil.copyfile(ROOT / "oracle/compare.rs", tree / example)
    env = dict(os.environ, RUSTFLAGS="--cfg exact_native", AH_ABI=str(WORK / "abi"),
               CARGO_PROFILE_DEV_DEBUG="0")
    output = run(["cargo", "rustc", "--offline", "--locked", "--message-format=json",
                  "--config", "profile.dev.package.exact-android.opt-level=3",
                  "-p", "exact-android", "--example", "compare", "--",
                  "-L", str(WORK), "-l", "static=fields"], tree, env=env)
    binary, = [r["executable"] for r in map(json.loads, output.splitlines())
               if r.get("executable") and r["target"]["name"] == "compare"]
    return run([binary, mode])


def modules():
    base = ROOT / "vendor/base/text.lsrk"
    latest = sorted((ROOT / "../../base/snapshot").glob("[0-9][0-9][0-9]"))
    if latest:
        same = [d.name for d in latest if (d / base.name).read_bytes() == base.read_bytes()]
        print("base/text.lsrk matches", same)
        assert latest[-1].name in same
    elif "KMUTATE_ROOT" not in os.environ:
        raise SystemExit("missing published base snapshot")
    for path in [base, ROOT / "types.lsrk", ROOT / "delta/rgba.lsrk", *sorted((ROOT / "lead").glob("*.lsrk"))]:
        shutil.copyfile(path, WORK / path.name)
    scene = ROOT / "vendor/scene/bytes.lsrk"
    with (WORK / "hints.lsrk").open("a") as sink:
        sink.write(scene.read_text())
    (WORK / "abi").mkdir(exist_ok=True)
    if "KMUTATE_ROOT" not in os.environ and sys.argv[1:2] != ["replay"]:
        return combined.joined(WORK, combined.groups())


def build():
    results = {}
    for target, extra in [
        ("native", ["--static-lib", "libfields.a", "--emit-abi", "abi"]),
        ("wasm32", ["--target=wasm32", "-o", "fields.wasm"]),
    ]:
        out = run([LASER, "build", "hybrid.lsrk", "--release", "--lean", *extra])
        print(out)
        approved, total = map(int, re.search(r"LEAN (\d+)/(\d+)", out).groups())
        results[target] = dict(approved=approved, residual=total - approved)
    return results


def literal(name, buf):
    raw = "".join(f"\\x{b:02x}" for b in buf)
    return f'const AH_{name}: Slice[u8]=b"{raw}"\n'


def unhex(s):
    return b"" if s in ("!", "-") else bytes.fromhex(s)


def replay(vectors):
    import struct
    tables = {"T":bytearray(), "U":bytearray(), "H":bytearray(), "R":bytearray()}
    for line in vectors.splitlines():
        tag, *items = line.split()
        buf = tables[tag]
        if tag == "T":
            buf.extend(struct.pack("<17I", *map(int, items)))
        if tag == "R":
            def state(fields):
                texts = list(map(unhex, fields[:4]))
                header = bytes([*map(len,texts), int(fields[3]!="!"), *map(int,fields[4:])])
                return header, b"".join(texts)
            text = unhex(items[3])
            before, old = state(items[4:11])
            after, new = state(items[11:])
            row = bytes([*map(int,items[:3]),len(text)]) + before + after + text + old + new
            buf.extend(struct.pack("<I", len(row)) + row)
        if tag == "H":
            data, want = map(unhex, items[3:])
            assert len(data) % 44 == 0
            buf.extend(struct.pack("<5I", *map(int, items[:3]), len(data)//4, len(want)) + data + want)
        if tag == "U":
            units, want = map(unhex, items)
            n = 0xffffffff if items[1]=="!" else len(want)
            buf.extend(struct.pack("<II", len(units), n) + units + want)
    headers = []
    code = []
    pattern = sys.argv[2] if len(sys.argv)==3 and sys.argv[1]=="replay" else "*"
    for path in sorted((ROOT / "oracle").glob(pattern+"_test.lsrk")):
        for line in path.read_text().splitlines():
            (headers if line.startswith("from ") else code).append(line)
    constants = [literal(name, buf) for name, buf in tables.items() if "AH_" + name in "\n".join(code)]
    (WORK / "replay.lsrk").write_text("\n".join(headers + constants + code) + "\n")
    out = run([LASER, "test", "replay.lsrk"])
    print(out)
    passed, total = map(int, re.search(r"(\d+)/(\d+) passed", out).groups())
    assert total == passed > 0 and "Native -O3 == ASan/UBSan == Pilot" in out
    return dict(vectors=len(vectors.splitlines()), tests=passed, arms=3)


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "check"
    release = modules()
    if release is not None:
        import published
        release.extend(published.compose(ROOT, WORK))
    if mode == "jvm":
        lean = build()
        workspace()
        result = integration.integration(ROOT,WORK,FLAGS,FEATURES,LOG,jvm=True)
        report = dict(compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],
                      adapter=result,release_inputs=release,rung1=lean,commands=LOG)
        (WORK / "jvm.json").write_text(json.dumps(report,indent=2)+"\n")
        return
    if mode == "bench":
        build()
        print(compare(workspace(), mode))
        return
    if mode == "build":
        build()
        return
    path = ROOT / "oracle/vectors.txt"
    if mode == "replay":
        replay(path.read_text())
        return
    if mode not in ("check", "audit"):
        raise SystemExit("use check, audit, build, replay [module], jvm or bench")
    if harvest() != path.read_text():
        raise SystemExit("Rust vectors changed. Inspect $WORK/actual.txt")
    evidence = dict(compiler=os.environ["K_PIN"], exact3=os.environ["EXACT3_PIN"],
                    rustc=run(["rustc", "--version"]).strip(), host=platform.platform())
    evidence["assignment"] = assignments()
    evidence["comparison_rustflags"] = "--cfg exact_native"
    evidence["rustflags"] = FLAGS
    evidence["package_cfg"] = "exact_native_views exact_local_calls"
    tree = WORK / "stock"
    users = run(["cargo","tree","--offline","--locked","--workspace",
                 "-i","exact-android","--depth","1"], tree)
    evidence["workspace_dependents"] = len(users.strip().splitlines()) - 1
    stock = ["cargo","test","--offline","--locked","-p","exact-android",*FEATURES,
             "--lib","--test","fields_1246"]
    LOG.append(" ".join(stock))
    evidence["reference"] = integration.suite(tree, stock, dict(os.environ, RUSTFLAGS=FLAGS,
        RUST_TEST_THREADS="2"), WORK / "reference.log")
    evidence["release_inputs"] = release
    evidence["rung1"] = build()
    vectors = path.read_text()
    evidence["differential"] = replay(vectors)
    evidence["differential"]["cases"] = {
        tag: sum(l.startswith(tag + " ") for l in vectors.splitlines()) for tag in "THUR"
    }
    evidence["wasm_vectors"] = int(run(["node", str(ROOT / "oracle/wasm.js"), str(path)]))
    assert evidence["wasm_vectors"] == evidence["differential"]["vectors"]
    comparisons = compare(tree, "compare")
    print(comparisons,flush=True)
    evidence["native_comparisons"] = {name:[int(n),int(count)]
        for name,n,count in map(str.split, comparisons.splitlines())}
    assert set(evidence["native_comparisons"]) == {"utf16","traits","reconcile","hints"}
    assert all(n>=1_000_000 for n,count in evidence["native_comparisons"].values())
    evidence["adapter"] = integration.integration(ROOT,WORK,FLAGS,FEATURES,LOG)
    release_workspace()
    LOG.append("$LASER test replay.lsrk for each fault in oracle/mutations.py")
    evidence["rung2"] = dict(refused=mutations.directed(WORK,LASER))
    evidence["mechanical"] = dict(
        source="kmutate" if mode == "audit" else "archived kmutate reports in oracle/",
        reproduce="./check.sh audit", results=sweep.review(ROOT, WORK, mode == "audit"))
    reason = "no downstream package in the Cargo workspace" if not evidence["workspace_dependents"] else "dependent tests pending"
    evidence["rung3"] = dict(established=False, reason=reason)
    evidence["commands"] = LOG
    (ROOT / "evidence.json").write_text(json.dumps(evidence, indent=2) + "\n")


if __name__ == "__main__":
    main()
