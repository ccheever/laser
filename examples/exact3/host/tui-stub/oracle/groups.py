"""Use the published writer order for the cross-file probe and joined archive."""
import csv
import json
from pathlib import Path
import re
import shutil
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
    result = json.loads(run(laser, "test", entry, "--json"))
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


def joined(run, tmp, laser, lead, root):
    groups, expected = inventory()
    actual = {str(f.relative_to(root)) for f in (root / "host/tui-stub").rglob("*.rs")}
    assert actual == expected, actual ^ expected
    checks, files, missing = [], [], []
    for name, row in groups.items():
        folder = Path(name)
        if not folder.is_dir():
            assert row["state"] == "open", name
            missing.append(name)
            continue
        if name == "reload" and not (folder / "check.sh").is_file():
            continue  # The root driver checks this owner directly.
        if (folder / "check.sh").is_file():
            run("bash", "-c", 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; . "$0"', "./check.sh", cwd=folder)
            checks.append(name)
        group_files = members(name)
        if name == "reload":
            continue
        if name == "surface":
            assert group_files == [implementation(key) for key in SURFACE]
        else:
            files.extend(group_files)
    # Lead modules are also linked into the scratch Rust package. Other
    # owners keep their own adapters and checks, with one cross-group link.
    parts = [lead]
    seen = {p.read_bytes() for p in Path("vendor").rglob("*.lsrk")}
    seen.add(Path("types.lsrk").read_bytes())
    for path in files:
        raw = path.read_bytes()
        if raw not in seen:
            parts.append(raw.decode())
            seen.add(raw)
    imports = []
    code = []
    for part in parts:
        for line in part.splitlines():
            if line.startswith("from "):
                if '"types.lsrk"' in line and line not in imports:
                    imports.append(line)
            else:
                code.append(line)
    entry = tmp / "joined.lsrk"
    entry.write_text("\n".join(imports + code) + "\n")
    build = json.loads(run(laser, "build", entry, "--release", "--lean",
                           "--static-lib", tmp / "libjoined.a", "--json"))
    assert build["ok"] and build["verification_mode"] == "lean4"
    return dict(order=[name for name in groups if name not in missing], checked=checks,
                absent=missing, additional_sources=list(map(str, files)), inventory=len(actual),
                approved=build["lean_approved"], residual=build["lean_total"]-build["lean_approved"])
