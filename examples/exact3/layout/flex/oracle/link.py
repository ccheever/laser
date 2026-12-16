"""Launch landed checks in dependency order and build one copy of each declaration."""
from concurrent.futures import ThreadPoolExecutor
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import seams
from schema import probe, projections
from workspace import LASER, OUT, run


def base_files():
    root = Path("vendor/base")
    published = sorted(p for p in Path("../../base/snapshot").iterdir() if p.name.isdigit())
    matches = {}
    for path in sorted(root.rglob("*")):
        if not path.is_file():
            continue
        if path.name == "snapshot":
            label = path.read_text().strip()
            assert any(p.name == label for p in published)
            continue
        relative = path.relative_to(root)
        if relative.parts[0].isdigit():
            relative = Path(*relative.parts[1:])
        data = path.read_bytes()
        equal = [p.name for p in published
                 if (p/relative).is_file() and (p/relative).read_bytes() == data]
        print(path, "matches base", equal)
        assert equal, f"{path} differs from all published snapshots"
        matches[str(path)] = equal
    assert matches
    return matches


def coverage():
    rows = []
    with open("GROUPS.tsv") as f:
        groups = list(csv.DictReader(f, delimiter="\t"))
    for group in groups:
        folder = Path("." if group["group"]=="core" else group["group"])
        with (folder/"coverage.csv").open() as f:
            entries = list(csv.DictReader(f))
        assert sorted(group["paths"].split(","))==sorted(r["rust_path"] for r in entries)
        for row in entries:
            row["k_paths"]=" ".join(str(folder/p) for p in row["k_paths"].split())
            rows.append(row)
    return sorted(rows, key=lambda row:row["rust_path"])


def assignments():
    rows = coverage()
    sizes = {r["rust_path"]: int(r["rust_lines"]) for r in rows}
    assert len(sizes) == len(rows) == 22
    groups = {}
    with open("GROUPS.tsv") as f:
        table = csv.DictReader(f, delimiter="\t")
        assert table.fieldnames == ["group", "paths", "needs", "ready", "state"]
        for row in table:
            name = row["group"]
            assert name not in groups and re.fullmatch("[a-z0-9_]+", name)
            assert row["needs"] == "-" or set(row["needs"].split(",")) <= groups.keys()
            assert row["ready"] in ("yes", "no") and row["state"] in ("lead", "open", "done")
            lines = sum(sizes.pop(path) for path in row["paths"].split(","))
            assert 800 <= lines <= 6000, (name, lines)
            groups[name] = lines
    assert not sizes
    return groups


def production(folder, target):
    manifest = folder / ("SOURCES." + target)
    if not manifest.exists():
        manifest = folder / "SOURCES"
    if manifest.exists():
        paths = [folder / s.strip() for s in manifest.read_text().splitlines()
                 if s.strip() and not s.lstrip().startswith("#")]
    else:
        paths = sorted(p for p in folder.rglob("*.lsrk")
                       if not {"oracle", "tests", "vendor", "fixtures"} & set(p.parts)
                       and p.stem not in ("bench", "test", "tests") and not p.stem.startswith("test_")
                       and not p.stem.endswith("_tests"))
    for path in paths:
        assert folder.resolve() in path.resolve().parents and path.is_file() and path.suffix == ".lsrk", path
    return list(map(str, paths))


def joined(paths):
    assert len(paths) == len(set(paths))
    owners, calls = {}, set()
    parts = []
    for path in paths:
        source = Path(path).read_text()
        clean = re.sub(r"//[^\n]*", "", source)
        for name in re.findall(r"^(?:pub )?(?:fn|record|sum|owner|slab|const) +(\w+)", clean, re.M):
            if name in owners:
                raise ValueError(f"duplicate {name} in {path} and {owners[name]}")
            owners[name] = path
        calls.update(re.findall(r"\b((?:fx_|la_|lu_|lb_|base_|Fx[A-Z]|La[A-Z]|Lu[A-Z]|Lb[A-Z])\w*)\(", clean))
        parts.extend(line for line in source.splitlines() if not line.startswith('from "'))
    missing = sorted(calls - owners.keys())
    if missing:
        raise ValueError(f"unresolved joined calls {missing}")
    return "\n".join(parts) + "\n", len(owners)


def build(groups, target):
    paths = Path("vendor/SOURCES").read_text().splitlines()
    if target == "wasm32":
        native = ("unit/distribution.lsrk", "bands/index.lsrk", "bands/tree.lsrk")
        paths = [p for p in paths if not p.endswith(native)]
    paths.append("shared.lsrk")
    paths.extend(map(str, seams.paths()))
    for group in groups:
        paths.extend(production(Path(group), target))
    body, symbols = joined(paths)
    name = f"link_{target}.lsrk"
    (OUT / name).write_text(body)
    args = ["build", name, f"--target={target}", "--release", "--lean", "--json"]
    result = json.loads(run(LASER, *args, log=target + "-link.json").stdout)
    assert result["ok"] and result["verification_mode"] == "lean4"
    total, approved = result["lean_total"], result["lean_approved"]
    print(target, "combined", symbols, "symbols", approved, "of", total, "approved")
    return dict(command="laser " + " ".join(args), paths=paths,
                sha256=hashlib.sha256(body.encode()).hexdigest(), symbols=symbols,
                approved=approved, total=total, residual=total-approved)


def check_groups(groups):
    # Landed groups read their dependencies from the checkout. Each
    # observation, binding and integrated build has its own output path.
    jobs = int(os.environ.get("FX_GROUP_JOBS", "1"))
    assert jobs in (1, 2)
    controls = int(os.environ.get("FX_CONTROL_JOBS", "1"))
    assert 1 <= controls <= 4 and jobs * controls <= 4

    def check(name):
        script = Path(name) / "check.sh"
        print("checking", name, flush=True)
        env = dict(os.environ, FX_CHECK_GROUP=name)
        if "LANE_ROOT" in env:
            env["BASH_ENV"] = str(Path(env["LANE_ROOT"]) / "lane-env.sh")
        res = subprocess.run(["bash", "./check.sh"], cwd=name, env=env)
        return name, dict(command=str(script), status=res.returncode)

    names = [name for name in groups if (Path(name)/"check.sh").is_file()]
    with ThreadPoolExecutor(max_workers=jobs) as executor:
        return dict(executor.map(check, names))


def link(checks):
    from shared_samples import verify
    verify()
    groups = assignments()
    data = dict(assignments=groups, base=base_files(), targets={}, imports=probe())
    data["shared"] = {p.stem: seams.check(p.stem) for p in seams.paths()}
    data["shared"]["provider"] = seams.check("provider")
    if checks:
        data["checks"] = check_groups(groups)
        data["projections"] = projections()
    errors = []
    for target in ("native64", "wasm32"):
        try:
            data["targets"][target] = build(groups, target)
        except Exception as exc:
            print(target, exc, flush=True)
            errors.append(target)
    errors.extend(g for g, result in data.get("checks", {}).items() if result["status"])
    data["failed"] = errors
    if errors:
        (OUT / "failed-link.json").write_text(json.dumps(data, indent=2) + "\n")
        raise RuntimeError("failed combined checks " + ", ".join(errors))
    return data


if __name__ == "__main__":
    checks = "--checks" in sys.argv
    report = Path("vendor/link.json") if checks else OUT / "build-link.json"
    report.write_text(json.dumps(link(checks), indent=2) + "\n")
