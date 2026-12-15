"""Run the lead and landed writers in GROUPS order. Keep their evidence separate."""
from pathlib import Path
import csv
import hashlib
import json
import re
import shutil
import sys

import check as core

root = Path.cwd()
work = core.work / "combined"
result = {"commands": [], "groups": {}, "failures": []}


def manifest():
    rows = list(csv.DictReader(open("GROUPS.tsv"), delimiter="\t"))
    assert list(rows[0]) == ["group", "paths", "needs", "ready", "state"]
    ledger = {}
    assert not Path("coverage.csv").exists()
    for row in rows:
        own = set(row["paths"].split(","))
        for item in csv.DictReader(open(Path(row["group"])/"coverage.csv")):
            path = item["rust_path"]
            assert path in own and path not in ledger
            ledger[path] = int(item["rust_lines"])
    assert set(ledger) == {p for p in core.identity["source_sha256"] if p.endswith(".rs")}

    assigned = set()
    ordered = []
    for row in rows:
        name = row["group"]
        assert re.fullmatch("[a-z0-9_]+", name) and name not in ordered
        assert row["ready"] in ("yes", "no") and row["state"] in ("done", "lead", "open")
        needs = row["needs"]
        assert needs == "-" or set(needs.split(",")) <= set(ordered)
        paths = row["paths"].split(",")
        assert len(set(paths)) == len(paths) and not assigned.intersection(paths)
        assert 800 <= sum(ledger[p] for p in paths) <= 6000
        assigned.update(paths)
        ordered.append(name)
    assert assigned == set(ledger) and ordered[0] == "core"
    return ordered


def records():
    # Both consumers construct and read every field. Only scalar checks cross files.
    d = work / "records"
    schema = Path("types.lsrk").read_text()
    core.write(d / "types.lsrk", schema)
    structs = re.findall(r"^pub record (\w+):\n((?:\t.*\n)+)", schema, re.M)
    assert len(structs) == schema.count("pub record ") > 0
    imports = 'from "types.lsrk" import ' + ", ".join(name for name, _ in structs) + "\n"
    methods = ""
    checks = ""
    fields = 0
    for i, (name, body) in enumerate(structs):
        names = re.findall(r"^\t(\w+): (?:i32|u32|i64|u64|u8)$", body, re.M)
        assert len(names) == len(body.splitlines()) > 0, name
        fields += len(names)
        args = ", ".join(f"{key}: {j}" for j, key in enumerate(names, 1))
        methods += f"pub fn probe_{i}(seed: u32) -> u32:\n\tlet x={name}({args})\n"
        for j, key in enumerate(names, 1):
            methods += f"\tif x.{key}!={j}: return 1\n"
        methods += "\treturn seed\n"
        checks += f"\tif probe_{i}(seed: 0)!=0: return {i+1}\n"
    core.write(d / "probe.lsrk", imports + methods)
    calls = ", ".join(f"probe_{i}" for i in range(len(structs)))
    mirror = methods.replace("pub fn probe_", "fn mirror_")
    app = imports + 'from "probe.lsrk" import ' + calls + "\n" + mirror
    app += "pub fn main() -> u32:\n" + checks + checks.replace("probe_", "mirror_") + "\treturn 0\n"
    core.write(d / "app.lsrk", app)
    assert json.loads(core.run(core.laser, "check", d / "app.lsrk", "--json"))["ok"]
    assert core.run(core.laser, "run", d / "app.lsrk", "--entry", "main", "--release").strip() == "0"
    result["sibling_imports"] = dict(records=len(structs), fields=fields, consumers=2)


def sources(group):
    folder = root / group
    order = folder / "JOIN.txt"
    if order.exists():
        return [folder / line.strip() for line in order.read_text().splitlines()
                if line.strip() and not line.lstrip().startswith("#")]
    return sorted(p for p in folder.rglob("*.lsrk")
                  if not set(p.relative_to(folder).parts[:-1]) & {"oracle", "tests", "vendor", "fixtures"}
                  and not p.name.startswith(("test_", "smoke.")))


def assembly(files):
    from providers import select
    providers=list(dict.fromkeys(p.parent/"PROVIDERS" for p in files if (p.parent/"PROVIDERS").is_file()))
    pieces = [core.library()]
    if providers:
        pieces.append(select(providers))
    for p in files:
        code = p.read_text()
        pieces.append(re.sub(r"(?m)^from .*\n", "", code))
    body = "\n".join(pieces)
    names = re.findall(r"(?m)^(?:pub )?(?:fn|record|sum|const|owner) (\w+)", body)
    seen = set()
    for name in names:
        if name in seen:
            raise ValueError("duplicate joined declaration " + name)
        seen.add(name)
    plain = re.sub(r'"(?:[^"\\]|\\.)*"|//[^\n]*', '', body)
    calls = set(re.findall(r"\b((?:base|forma)_\w+)\(", plain))
    assert not calls.difference(seen), sorted(calls.difference(seen))
    return body


def joined(files):
    body=assembly(files)
    src = work / "combined.lsrk"
    core.write(src, body)
    result["sha256"] = hashlib.sha256(body.encode()).hexdigest()
    core.verify(src, "native64")
    data = json.loads(core.run(core.laser, "build", src, "--release", "--lean",
                               "--static-lib", work / "libcombined.a", "--json"))
    assert data["ok"] and data["verification_mode"] == "lean4"


def attempt(name, task):
    try:
        task()
        print(name, "passed", flush=True)
        return True
    except Exception as err:
        message = f"{name}: {err}"
        result["failures"].append(message)
        print(message, file=sys.stderr, flush=True)
        return False


def run_group(group):
    # Checks regenerate local evidence. Run in a mirror to leave the writer's tree intact.
    dst = work / "forma"
    if dst.exists():
        shutil.rmtree(dst)
    shutil.copytree(root, dst, symlinks=True)
    check = dst / group / "check.sh"
    assert check.is_file()
    if re.search(r"/k-port/lanes/", check.read_text()):
        raise ValueError("group launcher must use the supplied environment")
    log = core.run(str(check), cwd=check.parent)
    core.write(work / (group + ".log"), log)


def main():
    work.mkdir(exist_ok=True, parents=True)
    core.stage = result
    groups = manifest()
    files = []
    import unicode
    attempt("Unicode whitespace", unicode.verify)
    attempt("shared records", records)
    for name in groups:
        if name == "core":
            continue
        paths = sources(name)
        check = (root / name / "check.sh").is_file()
        if not paths and not check:
            continue
        info = result["groups"][name] = {"sources": [str(p.relative_to(root)) for p in paths]}
        files.extend(paths)
        if check:
            info["passed"] = attempt(name, lambda: run_group(name))
        else:
            info["check"] = "pending"
    attempt("combined library", lambda: joined(files))
    return not result["failures"]


if __name__ == "__main__":
    if len(sys.argv) == 1:
        # The core script owns its stock oracle, adapter and primary evidence.
        ok = attempt("core", lambda: core.run(sys.executable, "oracle/check.py"))
        if not attempt("aggregate", main):
            ok = False
        evidence = Path("evidence.json")
        doc = json.loads(evidence.read_text())
        result["compiler_pin"] = core.report["compiler_pin"]
        if doc["compiler_pin"] != result["compiler_pin"] or core.compiler_pin() != result["compiler_pin"]:
            result["failures"].append("compiler changed during combined check")
        doc["combined"] = result
        doc["failures"].extend(result["failures"])
        core.write(evidence, json.dumps(doc, indent=2)+"\n")
        sys.exit(0 if ok and not result["failures"] else 1)
