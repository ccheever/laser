"""Check the published ownership ledger and join the landed engine modules."""
from collections import Counter
from pathlib import Path
import csv
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
from assemble import here, scratch, assemble, assembly_paths
import retire


def assignments():
    with (here / "GROUPS.tsv").open() as f:
        rows = csv.DictReader(f, delimiter="\t")
        assert rows.fieldnames == ["group", "paths", "needs", "ready", "state"]
        groups = {}
        for row in rows:
            g = row["group"]
            assert re.fullmatch("[a-z0-9_]+", g) and g not in groups
            assert row["state"] in {"done", "lead", "open"} and row["ready"] in {"yes", "no"}
            assert row["needs"] == "-" or set(row["needs"].split(",")) <= groups.keys()
            groups[g] = row["paths"].split(",")
    return groups


def inventory():
    from workspace import src
    groups = assignments()
    paths = [path for group in groups.values() for path in group]
    files = {str(p.relative_to(src)) for p in (src / "text/engine").rglob("*.rs")}
    assert Counter(paths) == Counter(files)
    for name, assigned in groups.items():
        table = (here if name == "core" else here / name) / "coverage.csv"
        if table.is_file():
            with table.open() as f:
                claims = list(csv.DictReader(f))
            claimed = [r["rust_path"] for r in claims]
            assert len(claimed) == len(set(claimed)), table
            assert set(claimed) == set(assigned), table
            for row in claims:
                path = src / row["rust_path"]
                data = path.read_bytes()
                lines = data.count(b"\n")
                # Older group ledgers included the terminal empty field.
                legacy = name not in {"core", "bidi"} and data.endswith(b"\n")
                assert int(row["rust_lines"]) in (lines, lines + int(legacy)), path
                assert all((here/p).is_file() for p in row["k_paths"].split()), row
        else:
            raise FileNotFoundError(table)
    return groups


def sections():
    with (here / "GROUPS.tsv").open() as f:
        return [row["group"] for row in csv.DictReader(f, delimiter="\t")
                if (here / row["group"] / "oracle" / "stage.py").exists() and row["group"]!="flow"]


def members(g, native=False):
    root = here / g
    if g == "core" or not root.is_dir():
        return []
    manifest = root / "join.txt"
    if manifest.is_file():
        paths = [root / line.strip() for line in manifest.read_text().splitlines()
                 if line.strip() and not line.startswith("#")]
    else:
        paths = sorted(root.glob("*.lsrk"))
    if native and (root / "native.txt").is_file():
        paths.extend(root / name.strip() for name in (root / "native.txt").read_text().splitlines()
                     if name.strip() and not name.startswith("#"))
    for p in paths:
        assert p.is_file() and p.suffix == ".lsrk" and root in p.resolve().parents, p
    return paths


def fragment(p):
    text = re.sub(r'^from "[^"]+" import .+$', '', p.read_text(), flags=re.M)
    if p.parent == here/"shared":
        # A sibling arena loan is internal once the module graph is flattened.
        text = re.sub(r"^pub fn (?=[^\n]*Arena\[)", "fn ", text, flags=re.M)
    return text


def check_sources(paths, shared):
    # Inspect the tree independently of GROUPS.tsv. A missing assignment
    # or new core file must not silently shrink an otherwise valid build.
    included = set(assembly_paths()) | {retire.implementation} | set(shared) | set(paths)
    production = set(here.glob("*.lsrk"))
    for path in here.glob("*/*.lsrk"):
        if path.parent.name in {"oracle", "vendor"}:
            continue
        if path.parent.name == "shared" and path.name.endswith("_test.lsrk"):
            continue
        production.add(path)
    missing = sorted(str(p.relative_to(here)) for p in production - included)
    if missing:
        raise ValueError(f"production sources missing from joined program: {missing}")


def joined(groups):
    import seams
    shared = seams.files()
    with (here / "shared/checks.tsv").open() as table:
        published = {row["module"] for row in csv.DictReader(table, delimiter="\t")}
    missing = published - {p.stem for p in shared}
    if missing:
        raise ValueError(f"missing published shared modules: {sorted(missing)}")
    sections = [assemble(), *(fragment(p) for p in shared)]
    # Supply every shared La type once, along with the actual queue operations.
    layout = (here / "vendor/layout/shared.lsrk").read_text()
    queue = retire.source()
    support = (here / "vendor/layout/text/paragraph.lsrk").read_text()
    schema = (here / "shared.lsrk").read_text()
    common = [layout, support, queue[queue.index("// Port of the claim"):], schema]
    assert sections[0].count(schema)==1
    sections[0] = sections[0].replace(schema, "\n".join(common))
    paths = []
    core = ("parts", "scan", "owner", "scan_owner", "inline", "edges")
    # Owners use separate host bindings in the group checks.
    owners = {"core": ("owner", "scan_owner"), "flow": ("owner", "item_owner"),
              "bidi": ("owner", "css_owner"), "itemize": ("buffer",)}
    if "core" not in groups:
        raise ValueError("missing core assignment")
    for group in groups:
        if group == "core":
            files = [here / "core" / (stem + ".lsrk") for stem in core]
        else:
            files = members(group, native=True)
        if not files:
            raise ValueError(f"empty joined group {group}")
        for stem in owners.get(group, ()):
            path = here / group / (stem + ".lsrk")
            if not re.search(r"^owner \w+:$", path.read_text(), re.M):
                raise ValueError(f"missing owner declaration in {path}")
            if path not in files:
                files.append(path)
        paths.extend(files)
    check_sources(paths, shared)
    sections.extend(fragment(p) for p in paths)
    source = "\n".join(sections)
    names = Counter(re.findall(r'^(?:pub )?(?:record|owner|fn|const|sum) (\w+)', source, re.M))
    dup = [name for name, n in names.items() if n > 1]
    if dup:
        raise ValueError(f"duplicate joined names {dup}")
    unresolved = set()
    for p in paths:
        for line in re.findall(r'^from "[^"]+" import (.+)$', p.read_text(), re.M):
            unresolved.update(set(map(str.strip, line.split(","))) - names.keys())
    if unresolved:
        raise ValueError(f"unresolved imports {sorted(unresolved)}")
    (scratch / "joined.lsrk").write_text(source)
    return dict(paths=[str(p.relative_to(here)) for p in paths], symbols=len(names),
                sha256=hashlib.sha256(source.encode()).hexdigest())


def build(run, groups):
    result = joined(groups)
    laser = os.environ["LASER"]
    import seams
    result.update(seams.verify(run, laser, "joined.lsrk", "native64"))
    run(laser, "build", "joined.lsrk", "--target=native64", "--lean", "--release", "--emit-abi", "joined")
    run("clang", "-std=c11", "-O3", "-ffp-contract=off", "-c", "joined/joined.c", "-o", "joined.o")
    result["wasm32"] = seams.verify(run, laser, "joined.lsrk", "wasm32")
    run(laser,"build","joined.lsrk","--target=wasm32","--lean","--release","-o","joined.wasm")
    return result


def paragraph(run):
    import runpy
    return runpy.run_path(str(here / "flow/oracle/paragraph.py"))["owner"](run)


def check(run):
    groups = inventory()
    checked = {}
    failures = []
    for g in groups:
        if g == "core" or not (here / g).is_dir():
            continue
        if not (here / g / "check.sh").is_file():
            if members(g):
                failures.append(g + " has production files without check.sh")
            continue
        # A group writes its own evidence. Keep those writes off its branch.
        stage = scratch / "group_checks" / g
        if stage.exists():
            shutil.rmtree(stage)
        root = stage / "examples/exact3/text/engine"
        shutil.copytree(here, root)
        tmp = stage / "scratch"
        tmp.mkdir()
        env = dict(os.environ, ENGINE_SCRATCH=str(scratch), TMPDIR=str(tmp), CARGO_TARGET_DIR=str(tmp / "target"),
                   LASER_CACHE_DIR=str(tmp / "cache"))
        path = root / g / "evidence.json"
        path.unlink(missing_ok=True)
        if g in {"flow","itemize"}:
            # Both harnesses verify against the latest base snapshot.
            snapshot = here.parents[1]/"base/snapshot"
            latest = max(p for p in snapshot.iterdir() if p.name.isdecimal())
            for source in (here/"vendor/base").rglob("*"):
                if source.is_file():
                    rel = Path(*source.relative_to(here/"vendor/base").parts[1:])
                    target = root.parents[1]/"base/snapshot"/latest.name/rel
                    target.parent.mkdir(parents=True,exist_ok=True)
                    shutil.copyfile(latest/rel, target)
            # Use the original group runners bound by the published
            # mutation records. The combined run always uses this checkout.
            fixtures = here/"oracle/group_fixtures/31a620780c"
            for name in (["run.py", "groups.py"] if g=="itemize" else ["run.py"]):
                shutil.copyfile(fixtures/name, root/"oracle"/name)
        p = run("bash", "./check.sh", cwd=root / g, env=env, probe=True)
        (stage / "check.log").write_text(p.stdout)
        if p.returncode:
            print(p.stdout[-3000:], flush=True)
            failures.append(f"{g}/check.sh exited {p.returncode}")
        else:
            if g == "bidi":
                shutil.copyfile(tmp/"target/exact-text-bidi/evidence.json", path)
            elif g == "itemize":
                shutil.copyfile(scratch/"itemize/evidence.json", path)
            if not path.exists():
                failures.append(g + " wrote no evidence")
                continue
            data = json.loads(path.read_text())
            if not data.get("ok"):
                failures.append(g + " reported a failed check")
                continue
            checked[g] = "passed"
            if g in ["flow", *sections()]:
                # Record the local rerun here. Each lane owns its own evidence file.
                checked[g] = dict(result="passed", vectors=data["rungs"]["2"]["vectors"],
                                  passed_per_arm=data["rungs"]["2"]["passed_per_arm"],
                                  mutants=len(data["rungs"]["2"]["mutations_refused"]),
                                  wasm=data["rungs"]["1"]["wasm"])
    joined_result = build(run, groups)
    if failures:
        raise RuntimeError(", ".join(failures))
    import seams
    return dict(checks=checked, joined=joined_result,siblings=seams.check(run))


def build_command(*args):
    print(" ".join(args), flush=True)
    proc = subprocess.run(args, cwd=scratch, text=True, stdout=subprocess.PIPE)
    if proc.returncode:
        print(proc.stdout, file=sys.stderr)
        raise SystemExit(proc.returncode)
    return proc.stdout


if __name__ == "__main__":
    order = assignments()
    if sys.argv[1:] == ["build"]:
        result = build(build_command, order)
    elif len(sys.argv) == 1:
        result = joined(order)
    else:
        raise SystemExit("usage: python3 oracle/groups.py [build]")
    print(json.dumps(result, indent=2))
