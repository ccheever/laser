"""Compile the available upstream declarations and helpers with flex core."""
import csv
import hashlib
import json
from pathlib import Path
import re
from workspace import LASER, OUT, run


def assignments():
    names = set()
    paths = []
    with open("GROUPS.tsv") as f:
        for row in csv.DictReader(f, delimiter="\t"):
            assert row["group"] not in names
            assert row["needs"] == "-" or set(row["needs"].split(",")) <= names
            names.add(row["group"])
            paths.extend(row["paths"].split(","))
    with open("coverage.csv") as f:
        assert len(paths) == len(set(paths)) == 22
        assert set(paths) == {r["rust_path"] for r in csv.DictReader(f)}
    return dict(groups=len(names), files=len(paths))


def link():
    data = dict(assignments=assignments(), targets={})
    for target in ("native64", "wasm32"):
        paths = Path("vendor/SOURCES").read_text().splitlines()
        if target == "wasm32":
            # The freestanding runtime lacks Arena. Flex core calls none of these owners.
            native = ("unit/distribution.lsrk", "bands/index.lsrk", "bands/tree.lsrk")
            paths = [p for p in paths if not p.endswith(native)]
        paths.extend(["shared.lsrk", "core/alignment.lsrk", "core/distribution.lsrk"])
        body = "\n".join(line for p in paths for line in Path(p).read_text().splitlines()
                         if not line.startswith('from "')) + "\n"
        names = re.findall(r"^(?:pub )?(?:fn|record|sum|owner|const) +(\w+)", body, re.M)
        assert len(names) == len(set(names))
        name = f"link_{target}.lsrk"
        (OUT / name).write_text(body)
        args = ["build", name, f"--target={target}", "--release", "--lean", "--json"]
        result = json.loads(run(LASER, *args, log=target + "-link.json").stdout)
        assert result["ok"] and result["verification_mode"] == "lean4"
        total, approved = result["lean_total"], result["lean_approved"]
        data["targets"][target] = dict(command="laser " + " ".join(args), paths=paths,
                                       sha256=hashlib.sha256(body.encode()).hexdigest(),
                                       symbols=len(names), approved=approved, total=total,
                                       residual=total-approved)
        print(target, "vendor and core", len(names), "symbols", approved, "of", total, "approved")
    return data


if __name__ == "__main__":
    Path("vendor/link.json").write_text(json.dumps(link(), indent=2) + "\n")
