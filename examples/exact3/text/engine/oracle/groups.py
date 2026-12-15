"""Check the published ownership ledger and join the landed engine modules."""
from collections import Counter
from pathlib import Path
import csv
import hashlib
import json
import os
import re
import shutil
from assemble import here, scratch, assemble
import retire


def inventory():
    from workspace import src
    with (here / "GROUPS.tsv").open() as f:
        rows = csv.DictReader(f, delimiter="\t")
        assert rows.fieldnames == ["group", "paths", "needs", "ready", "state"]
        groups = {}
        paths = []
        for row in rows:
            g = row["group"]
            assert re.fullmatch("[a-z0-9_]+", g) and g not in groups
            assert row["state"] in {"done", "lead", "open"} and row["ready"] in {"yes", "no"}
            assert row["needs"] == "-" or set(row["needs"].split(",")) <= groups.keys()
            groups[g] = row["paths"].split(",")
            paths.extend(groups[g])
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
                assert len(path.read_text().split("\n"))==int(row["rust_lines"]), path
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


def joined(groups):
    import seams
    sections = [assemble(), *(fragment(p) for p in seams.files())]
    # Supply every shared La type once, along with the actual queue operations.
    layout = (here / "vendor/layout/shared.lsrk").read_text()
    queue = retire.source()
    support = (here / "vendor/layout/text/paragraph.lsrk").read_text()
    schema = (here / "shared.lsrk").read_text()
    common = [layout, support, queue[queue.index("// Port of the claim"):], schema]
    assert sections[0].count(schema)==1
    sections[0] = sections[0].replace(schema, "\n".join(common))
    sections.extend(fragment(here / "core" / name) for name in ("parts.lsrk", "scan.lsrk"))
    paths = [p for g in groups for p in members(g, native=True)]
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
    v = json.loads(run(laser, "verify", "joined.lsrk", "--target=native64", "--lean", "--json"))
    assert v["ok"] and v["lean_certify_ok"] and v["counterexamples"] == 0, v
    result.update(approved=v["lean_approved_sites"], residual=v["lean_total_sites"]-v["lean_approved_sites"])
    run(laser, "build", "joined.lsrk", "--target=native64", "--lean", "--release", "--emit-abi", "joined")
    run("clang", "-std=c11", "-O3", "-ffp-contract=off", "-c", "joined/joined.c", "-o", "joined.o")
    import seams
    result["wasm32"]=seams.verify(run,laser,"joined.lsrk","wasm32")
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
        env = dict(os.environ, TMPDIR=str(tmp), CARGO_TARGET_DIR=str(tmp / "target"),
                   LASER_CACHE_DIR=str(tmp / "cache"))
        p = run("bash", "./check.sh", cwd=root / g, env=env, probe=True)
        (stage / "check.log").write_text(p.stdout)
        if p.returncode:
            print(p.stdout[-3000:], flush=True)
            failures.append(f"{g}/check.sh exited {p.returncode}")
        else:
            path = root / g / "evidence.json"
            if path.exists():
                data = json.loads(path.read_text())
                if data.get("ok") is False:
                    failures.append(g + " reported a failed check")
            checked[g] = "passed"
            if path.exists() and g in ["flow", *sections()] and data.get("ok"):
                # This group belongs to the lead. Never write another lane's evidence.
                shutil.copyfile(path, here / g / "evidence.json")
                checked[g] = dict(result="passed", vectors=data["rungs"]["2"]["vectors"],
                                  passed_per_arm=data["rungs"]["2"]["passed_per_arm"],
                                  mutants=len(data["rungs"]["2"]["mutations_refused"]),
                                  wasm=data["rungs"]["1"]["wasm"])
    joined_result = build(run, groups)
    if failures:
        raise RuntimeError(", ".join(failures))
    import seams
    return dict(checks=checked, joined=joined_result,siblings=seams.check(run))


if __name__ == "__main__":
    with (here / "GROUPS.tsv").open() as f:
        order = [row["group"] for row in csv.DictReader(f, delimiter="\t")]
    print(json.dumps(joined(order), indent=2))
