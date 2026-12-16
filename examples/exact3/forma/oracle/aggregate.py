"""Run the lead and landed writers in GROUPS order. Keep their evidence separate."""
from pathlib import Path
import csv
import hashlib
import json
import re
import shutil
import sys

import check as core
from production import assembly, combined, sources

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
    # Construct and inspect in both consumers, then pass each record to the sibling.
    d = work / "records"
    schema = Path("types.lsrk").read_text()
    core.write(d / "types.lsrk", schema)
    structs = re.findall(r"^pub record (\w+):\n((?:\t.*\n)+)", schema, re.M)
    assert len(structs) == schema.count("pub record ") > 0
    imports = 'from "types.lsrk" import ' + ", ".join(name for name, _ in structs) + "\n"
    methods = ""
    checks = ""
    readers = ""
    cross = ""
    fields = 0
    for i, (name, body) in enumerate(structs):
        names = re.findall(r"^\t(\w+): (?:i32|u32|i64|u64|u8)$", body, re.M)
        assert len(names) == len(body.splitlines()) > 0, name
        fields += len(names)
        args = ", ".join(f"{key}: {j}" for j, key in enumerate(names, 1))
        methods += f"pub fn probe_{i}(seed: u32) -> u32:\n\tlet x={name}({args})\n"
        readers += f"pub fn read_{i}(x: {name}) -> u32:\n"
        cross += f"\tif read_{i}(x: {name}({args}))!=0: return {i+1}\n"
        for j, key in enumerate(names, 1):
            methods += f"\tif x.{key}!={j}: return 1\n"
            readers += f"\tif x.{key}!={j}: return 1\n"
        readers += "\treturn 0\n"
        methods += "\treturn seed\n"
        checks += f"\tif probe_{i}(seed: 0)!=0: return {i+1}\n"
    core.write(d / "probe.lsrk", imports + methods + readers)
    calls = ", ".join(f"probe_{i}, read_{i}" for i in range(len(structs)))
    mirror = methods.replace("pub fn probe_", "fn mirror_")
    app = imports + 'from "probe.lsrk" import ' + calls + "\n" + mirror
    app += "pub fn main() -> u32:\n" + checks + checks.replace("probe_", "mirror_") + cross + "\treturn 0\n"
    app += "@export_abi\npub fn test_forma_layouts() -> bool:\n\treturn main()==0\n"
    core.write(d / "app.lsrk", app)
    assert json.loads(core.run(core.laser, "check", d / "app.lsrk", "--json"))["ok"]
    assert core.run(core.laser, "run", d / "app.lsrk", "--entry", "main", "--release").strip() == "0"
    wasm = d / "app.wasm"
    build = json.loads(core.run(core.laser, "build", d / "app.lsrk", "--release", "--lean",
                                "--target=wasm32", "-o", wasm, "--json"))
    assert build["ok"] and build["verification_mode"] == "lean4"
    actual = json.loads(core.run("node", core.oracle / "wasm.mjs", wasm))
    assert actual == ["laser_test_forma_layouts"]
    result["sibling_imports"] = dict(records=len(structs), fields=fields, consumers=2, wasm=actual)


def joined(files):
    body=combined(files)
    src = work / "combined.lsrk"
    core.write(src, body)
    result["sha256"] = hashlib.sha256(body.encode()).hexdigest()
    core.verify(src, "native64")
    data = json.loads(core.run(core.laser, "build", src, "--release", "--lean",
                               "--static-lib", work / "libcombined.a", "--json"))
    assert data["ok"] and data["verification_mode"] == "lean4"
    core.verify(src, "wasm32")
    wasm = work / "combined.wasm"
    data = json.loads(core.run(core.laser, "build", src, "--release", "--lean",
                               "--target=wasm32", "--wasm-opt-size", "--wasm-ld-arg",
                               "-zstack-size=1048576", "-o", wasm, "--json"))
    assert data["ok"] and data["verification_mode"] == "lean4"
    result["wasm_bytes"] = data["wasm_bytes"]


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
    evidence = dst / group / "evidence.json"
    doc = json.loads(evidence.read_text())
    assert doc["compiler_pin"] == core.report["compiler_pin"]
    assert doc["rust_pin"] == core.report["rust_pin"] and doc["rustc"] == core.report["rustc"]
    assert not doc["failures"]
    info = result["groups"][group]
    info["evidence"] = doc
    info["evidence_sha256"] = hashlib.sha256(evidence.read_bytes()).hexdigest()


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
