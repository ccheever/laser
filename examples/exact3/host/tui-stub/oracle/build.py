"""Compile one production graph for both fleet targets without running the oracle."""
import csv
import json
import os
import re
from pathlib import Path
import shutil
import subprocess

from groups import combine, inventory, members
from sources import MODULES, VENDORS, implementation, production


def scalar_entry(code):
    # The group's private stack walker shares a name with the lead's
    # scalar export. The latter is part of the installed Rust ABI.
    return code.replace("fn tui_wire_walk(edit w:", "fn tui_wire_cursor(edit w:")


def storage():
    """Surface's two owners and its diagnostic formatter, in dependency order."""
    from runpy import run_path
    folder = Path("surface/storage")
    if not folder.is_dir():
        return []
    parts = []
    for path in run_path("surface/oracle/transport.py")["FORMAT"]:
        # The Plan snapshot includes five files from the same decimal
        # formatter. The newer records module appends NumAction.
        if path.name.startswith("num_") and Path("vendor/num").is_dir():
            provider = Path("vendor/num") / path.name.removeprefix("num_")
            if not provider.read_bytes().startswith(path.read_bytes()):
                raise ValueError(f"{path} differs from {provider}")
        else:
            parts.append(path.read_text())
    for name in ("registry", "transport", "messages"):
        code = (folder / (name + ".lsrk")).read_text()
        # The two adapters have distinct internal algorithms for
        # traversal and formatting. Retain the public scalar names.
        parts.append(code.replace("tui_wire_walk(", "tui_wire_cursor(")
                     .replace("tui_wire_kind(", "tui_wire_value_kind(")
                     .replace("tui_wire_debug(", "tui_wire_value_debug("))
    return parts


def stage(out):
    groups, _ = inventory()
    # production() already joins the original reload and surface modules
    # and their providers, including the private terminal declarations.
    parts = [scalar_entry(production())]
    included = {Path(p).resolve() for p in VENDORS}
    included.update(implementation(key).resolve() for key in MODULES)
    if Path("vendor/num").is_dir():
        from surface_units import NUM
        parts.extend(p.read_text() for p in NUM)
        included.update(p.resolve() for p in NUM)

    for name in groups:
        folder = Path(name)
        if not folder.is_dir():
            raise FileNotFoundError(folder)
        # Some order files describe a standalone probe. The remaining
        # top-level files are controllers linked only in the full crate.
        for path in members(name) + sorted(folder.glob("*.lsrk")):
            canonical = path.resolve()
            if canonical not in included:
                parts.append(path.read_text())
                included.add(canonical)

    if Path("controllers").is_dir():
        from surface_units import sources
        parts.extend(p.read_text() for p in sources())
    parts.extend(storage())

    # Keep live imports. K rejects unused imports, so include the
    # published modules that have no consumer as source in the entry.
    imports = {file for part in parts for file in re.findall(r'(?m)^from "([^"]+)" import ', part)}
    shutil.copyfile("types.lsrk", out / "types.lsrk")
    shutil.copyfile("shared/text.lsrk", out / "text.lsrk")
    with Path("shared/catalog.tsv").open() as stream:
        for row in csv.DictReader(stream, delimiter="\t"):
            file = row["module"] + ".lsrk"
            path = Path("shared", file)
            if file in imports:
                shutil.copyfile(path, out / file)
            else:
                # Arena operations are internal to a K call. Keeping them
                # public in the entry would expose an invalid Wasm ABI.
                parts.append(re.sub(r"(?m)^pub fn ", "fn ", path.read_text()))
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
