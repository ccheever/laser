"""Use the published writer order for the cross-file probe and joined archive."""
import csv
import json
from pathlib import Path
from laser_test import report as test_report
import re
import shutil
import reload_units
import surface_units
from sources import SURFACE, implementation


def inventory():
    with open("GROUPS.tsv") as src:
        reader = csv.DictReader(src, delimiter="\t")
        assert reader.fieldnames == "group paths needs ready state".split()
        rows = list(reader)
    groups = {}
    paths = set()
    for row in rows:
        group = row["group"]
        assert group not in groups and re.fullmatch("[a-z0-9_]+", group)
        assert row["ready"] in ("yes", "no") and row["state"] in ("lead", "open", "done")
        if row["needs"] != "-":
            assert set(row["needs"].split(",")) <= groups.keys()
        groups[group] = row
        for path in row["paths"].split(","):
            assert path not in paths and path.startswith("host/tui-stub/") and " " not in path
            paths.add(path)
    return groups, paths


def imports(run, tmp, laser):
    # Round-trip every field across an actual sibling call. No layout is
    # redeclared in the probe. Only the import and value expressions vary.
    root = tmp / "records"
    root.mkdir(exist_ok=True)
    shutil.copyfile("types.lsrk", root / "types.lsrk")
    src = Path("types.lsrk").read_text()
    records = re.findall(r"^pub record (Tui\w+):\n((?:\t\w+: [ui]\d+\n)+)", src, re.M)
    assert len(records) == src.count("pub record ") > 0
    declarations, functions, calls, tests = [], [], [], []
    for name, body in records:
        fields = re.findall(r"(\w+):", body)
        key = name[3:].lower()
        declarations.append(f'from "types.lsrk" import {name}')
        functions.append(f'pub fn tui_pass_{key}(item: {name}) -> {name}:\n\treturn item')
        calls.append(f'from "pass.lsrk" import tui_pass_{key}')
        values = ", ".join(f"{f}: {i+1}" for i, f in enumerate(fields))
        check = " and ".join(f"r.{f}=={i+1}" for i, f in enumerate(fields))
        tests.append(f'pub fn test_tui_shared_{key}() -> bool:\n'
                     f'\tlet r=tui_pass_{key}({name}({values}))\n\treturn {check}')
    (root / "pass.lsrk").write_text("\n".join(declarations + functions) + "\n")
    entry = root / "records.lsrk"
    entry.write_text("\n".join(declarations + calls + tests) + "\n")
    result = test_report(run(laser, "test", entry, "--json"), entry)
    wasm = root / "records.wasm"
    run(laser, "build", entry, "--release", "--lean", "--target=wasm32", "-o", wasm)
    n = int(run("node", "oracle/wasm.js", wasm))
    assert result["ok"] and result["passed"] == n == len(records)
    return dict(names=[r[0] for r in records], per_arm=n, arms=result["arms"], wasm=n)


def members(group):
    folder = Path(group)
    order = folder / "order"
    if order.is_file():
        files = [folder / x for line in order.read_text().splitlines()
                 if (x := line.partition("#")[0].strip())]
    else:
        files = sorted(folder.glob("*.lsrk"))
    assert all(f.is_file() and f.suffix == ".lsrk" for f in files), files
    return files


def coverage(groups, expected, root):
    """Match the published partition, source lengths and on-disk owners."""
    tables = set(Path(".").rglob("coverage.csv"))
    best = {}
    totals = {}
    for group, row in groups.items():
        reports = [Path("." if group == "reload" else group) / "coverage.csv"]
        if group == "surface":
            # One assignment, two independently checked adapters. Preserve
            # both ledgers and count only the strongest claim per Rust path.
            reports.append(Path("controllers/coverage.csv"))
        for table in reports:
            tables.remove(table)
            with table.open() as f:
                entries = list(csv.DictReader(f))
            assert [e["rust_path"] for e in entries] == row["paths"].split(","), table
            for e in entries:
                path = e["rust_path"]
                assert e["kind"] == ("test" if "/tests/" in path else "src")
                lines = len((root / path).read_bytes().splitlines())
                assert int(e["rust_lines"]) == lines, path
                status, rung = e["status"], int(e["rung"])
                assert 0 <= rung <= 4 and (status == "untouched") == (rung == 0)
                assert bool(e["k_paths"]) == bool(rung), path
                for source in e["k_paths"].split():
                    assert (table.parent / source).is_file(), source
                rank = (rung, status in ("complete", "replayed"))
                if path not in best or rank > best[path][0]:
                    best[path] = rank, status, lines
    assert not tables and best.keys() == expected, (tables, best.keys() ^ expected)
    for (rung, _), status, lines in best.values():
        counts = totals.setdefault(str(rung), {}).setdefault(status, dict(files=0, lines=0))
        counts["files"] += 1
        counts["lines"] += lines
    return totals


def combine(sources):
    imports = {}
    code = []
    for part in sources:
        for line in part.splitlines():
            if line.startswith("from "):
                path, _, names = line.partition(" import ")
                imports.setdefault(path,set()).update(names.split(", "))
            else:
                code.append(line)
    declarations = [path+" import "+", ".join(sorted(names)) for path,names in imports.items()]
    return "\n".join(declarations + code) + "\n"


def joined(run, tmp, laser, lead, root):
    import serve_units
    import unit_samples
    samples = unit_samples.verify("serve", serve_units)
    groups, expected = inventory()
    totals = {}
    if root is not None:
        actual = {str(f.relative_to(root)) for f in (root / "host/tui-stub").rglob("*.rs")}
        assert actual == expected, actual ^ expected
        totals = coverage(groups, expected, root)
    checks, files, missing = [], [], []
    for name, row in groups.items():
        folder = Path(name)
        if not folder.is_dir():
            assert row["state"] == "open", name
            missing.append(name)
            continue
        if root is not None:
            assert (folder / "check.sh").is_file(), name
            run("bash", "-c", 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; . "$0"', "./check.sh", cwd=folder)
            checks.append(name)
        group_files = members(name)
        if name == "reload":
            continue
        if name == "surface":
            assert group_files == [implementation(key) for key in SURFACE]
            if root is not None:
                run("./controllers/check.sh")
            files.extend(surface_units.sources())
        else:
            files.extend(group_files)
    # Lead modules are also linked into the scratch Rust package. Other
    # owners keep their own adapters and checks, with one cross-group link.
    from build import scalar_entry, storage
    parts = [scalar_entry(lead), *(p.read_text() for p in surface_units.NUM), *storage()]
    files.extend(reload_units.sources())
    files.extend(serve_units.sources())
    seen = {p.read_bytes() for p in Path("vendor").rglob("*.lsrk")}
    seen.add(Path("types.lsrk").read_bytes())
    for path in files:
        raw = path.read_bytes()
        if raw not in seen:
            parts.append(raw.decode())
            seen.add(raw)
    for helper in ("serve/policy", "serve/effects", "build/payload"):
        parts.append(Path(helper+".lsrk").read_text())
    for sibling in ("wake_callback", "property_request", "captured_logs", "source_signature"):
        shutil.copyfile(f"shared/{sibling}.lsrk", tmp/f"{sibling}.lsrk")
    reload_units.stage(tmp)
    surface_units.stage(tmp)
    serve_units.stage(tmp)

    entry = tmp / "joined.lsrk"
    entry.write_text(combine(parts))
    build = json.loads(run(laser, "build", entry, "--release", "--lean",
                           "--emit-abi", tmp, "--static-lib", tmp / "libjoined.a", "--json"))
    assert build["ok"] and build["verification_mode"] == "lean4"
    # Resolve each row via its defining sibling, and run every test together.
    probes = [entry.read_text(), Path("serve/oracle/helper-tests.lsrk").read_text(),
              Path("shared/text_test.lsrk").read_text()]
    probes.extend(reload_units.tests(key) for key in reload_units.UNITS)
    probes.extend(surface_units.tests(key) for key in surface_units.UNITS)
    for key in ("registry", "transport", "messages"):
        probes.append(Path("surface/oracle", key+".lsrk").read_text())
    probes.extend(serve_units.tests(key) for key in serve_units.UNITS)
    payload_test = Path("build/oracle/payload_test.lsrk").read_text()
    probes.append(payload_test[payload_test.index("\n"):])
    with open("shared/catalog.tsv") as src:
        siblings=list(csv.DictReader(src,delimiter="\t"))
    for item in siblings:
        name=item["module"]
        shutil.copyfile(f"shared/{name}.lsrk",tmp/f"{name}.lsrk")
        probes.append(Path(f"shared/tests/{name}_test.lsrk").read_text())
    checks_wasm=tmp/"combined.lsrk"
    checks_wasm.write_text(combine(probes))
    native=test_report(run(laser,"test",checks_wasm,"--json"), checks_wasm)
    assert native["ok"] and not native["fuel_exhausted"]
    assert set(native["arms"])=={"pilot","native-o3","native-asan-ubsan"}
    wasm=tmp/"combined.wasm"
    run(laser,"build",checks_wasm,"--release","--lean","--target=wasm32","-o",wasm)
    cases=int(run("node","oracle/wasm.js",wasm))
    assert cases==native["passed"] and cases>0
    return dict(serve_samples=samples, joint_wasm=cases,joint_native=cases,siblings=len(siblings),order=[name for name in groups if name not in missing], checked=checks,
                absent=missing, additional_sources=list(map(str, files)), inventory=len(expected), coverage=totals,
                approved=build["lean_approved"], residual=build["lean_total"]-build["lean_approved"])
