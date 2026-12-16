"""Compile one production graph for both fleet targets without running the oracle."""
import csv
import json
import os
import re
from pathlib import Path
import shutil
import subprocess

from groups import combine, inventory, members
import reload_units
from sources import MODULES, VENDORS, implementation, production


def scalar_entry(code):
    # The group's private stack walker shares a name with the lead's
    # scalar export. The latter is part of the installed Rust ABI.
    return code.replace("fn tui_wire_walk(edit w:", "fn tui_wire_cursor(edit w:")


def storage(included=None):
    """Surface's two owners and its diagnostic formatter, in dependency order."""
    from runpy import run_path
    folder = Path("surface/storage")
    parts = []
    formatter = run_path("surface/oracle/transport.py")["FORMAT"]
    owners = [folder / (name + ".lsrk") for name in ("registry", "transport", "messages")]
    if included is not None:
        included.update(p.resolve() for p in formatter + owners)
    numeric = {}
    if Path("oracle/surface_units.py").is_file():
        import surface_units
        numeric = {p.name.removeprefix("num_"): p for p in surface_units.NUM}
    for path in formatter:
        # Both consumers use Plan's num_text directly. Four other files
        # overlap with num, whose records module appends NumAction.
        if path.name.startswith("num_") and numeric:
            provider = numeric[path.name.removeprefix("num_")]
            if not provider.read_bytes().startswith(path.read_bytes()):
                raise ValueError(f"{path} differs from {provider}")
        else:
            parts.append(path.read_text())
    for path in owners:
        code = path.read_text()
        # The two adapters have distinct internal algorithms for
        # traversal and formatting. Retain the public scalar names.
        parts.append(code.replace("tui_wire_walk(", "tui_wire_cursor(")
                     .replace("tui_wire_kind(", "tui_wire_value_kind(")
                     .replace("tui_wire_debug(", "tui_wire_value_debug("))
    return parts


def check_sources(included):
    # Discover each landed group independently of GROUPS.tsv. A missing
    # manifest entry can otherwise leave a smaller, compilable program.
    roots = {p.parent for p in Path(".").glob("*/check.sh")} | {Path("vendor")}
    sources = set(Path(".").glob("*.lsrk"))
    for root in roots:
        sources.update(p for p in root.rglob("*.lsrk")
                       if not {"oracle", "tests", "repro"}.intersection(p.parts))
    sources.discard(Path("shared/text_test.lsrk"))
    missing = sorted(str(p) for p in sources if p.resolve() not in included)
    if missing:
        raise ValueError("unjoined production sources: " + ", ".join(missing))


def stage(out):
    groups, _ = inventory()
    # production() already joins the original reload and surface modules
    # and their providers, including the private terminal declarations.
    parts = [scalar_entry(production())]
    included = {Path(p).resolve() for p in VENDORS}
    included.update(implementation(key).resolve() for key in MODULES)
    # A group's order may cover only its scalar probe. Require the
    # remaining runtime inputs even if a partial checkout omits them.
    required = {
        "reload": reload_units.sources(),
        "serve": [Path("serve/policy.lsrk"), Path("serve/effects.lsrk")],
        "build": [Path("build/payload.lsrk")],
    }
    # The integration snapshot predates the two controller manifests.
    # When a manifest is present every source it names is mandatory.
    if Path("oracle/serve_units.py").is_file():
        import serve_units
        required["serve"].extend(serve_units.sources())
    controllers = []
    if Path("oracle/surface_units.py").is_file():
        import surface_units
        parts.extend(p.read_text() for p in surface_units.NUM)
        included.update(p.resolve() for p in surface_units.NUM)
        controllers = surface_units.sources()

    for name in groups:
        folder = Path(name)
        if not folder.is_dir():
            raise FileNotFoundError(folder)
        extra = set(folder.glob("*.lsrk")).union(required.get(name, ()))
        for path in members(name) + sorted(extra):
            canonical = path.resolve()
            if canonical not in included:
                parts.append(path.read_text())
                included.add(canonical)

    parts.extend(p.read_text() for p in controllers)
    included.update(p.resolve() for p in controllers)
    parts.extend(storage(included))

    # Keep live imports. K rejects unused imports, so include the
    # published modules that have no consumer as source in the entry.
    imports = {file for part in parts for file in re.findall(r'(?m)^from "([^"]+)" import ', part)}
    for path in (Path("types.lsrk"), Path("shared/text.lsrk")):
        shutil.copyfile(path, out / path.name)
        included.add(path.resolve())
    with Path("shared/catalog.tsv").open() as stream:
        for row in csv.DictReader(stream, delimiter="\t"):
            file = row["module"] + ".lsrk"
            path = Path("shared", file)
            included.add(path.resolve())
            if file in imports:
                shutil.copyfile(path, out / file)
            else:
                # Arena operations are internal to a K call. Keeping them
                # public in the entry would expose an invalid Wasm ABI.
                parts.append(re.sub(r"(?m)^pub fn ", "fn ", path.read_text()))
    check_sources(included)
    entry = out / "joined.lsrk"
    entry.write_text(combine(parts))
    return entry


def build(entry, target, flag, filename):
    output = entry.parent / filename
    cmd = [os.environ["LASER"], "build", entry, "--release", "--lean",
           "--target=" + target, flag, output, "--json"]
    print(" ".join(map(str, cmd)), flush=True)
    job = subprocess.run(cmd, stdout=subprocess.PIPE, text=True)
    if job.returncode:
        print(job.stdout, flush=True)
        raise SystemExit(job.returncode)
    result = json.loads(job.stdout)
    if not result["ok"] or result["verification_mode"] != "lean4" or not output.stat().st_size:
        raise SystemExit(f"{target} joined build failed: {result}")
    print(f'{target} Lean approved {result["lean_approved"]}/{result["lean_total"]}', flush=True)


if __name__ == "__main__":
    entry = stage(Path(os.environ["TMPDIR"]))
    build(entry, "native64", "--static-lib", "libjoined.a")
    build(entry, "wasm32", "-o", "joined.wasm")
