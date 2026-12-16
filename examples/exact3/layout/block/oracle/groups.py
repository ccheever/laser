"""Check the assignment, frozen schema and native production link together."""
import csv
from concurrent.futures import ThreadPoolExecutor
import os
import hashlib
import json
from pathlib import Path
import re
import shutil
import tempfile

from run import base_snapshot, join, laser, laser_tests, length_math, production, run, tmp, units


def assigned():
    with open("aggregate.csv") as src:
        rows = list(csv.DictReader(src))
    with open("GROUPS.tsv") as src:
        groups = list(csv.DictReader(src, delimiter="\t"))
    plan = Path("PLAN.md").read_text()
    sections = [line.split(" | ") for line in plan.splitlines() if line.startswith("| ")][1:]
    assert len(sections)==len(groups)
    sizes = {row["rust_path"]:int(row["rust_lines"]) for row in rows}
    names, paths = [], []
    for (label, files, _, _), row in zip(sections, groups):
        name = label[2:].split()[0]
        assert name==row["group"] and name not in names and re.fullmatch("[a-z0-9_]+", name)
        assert row["ready"] in ("yes","no") and row["state"] in ("done","lead","open")
        assert row["needs"]=="-" or set(row["needs"].split(",")) <= set(names)
        names.append(name)
        listed = ["layout/block/"+("" if p.startswith(("tests/", "examples/")) else "src/")+p+".rs"
                  for p in files.split(", ")]
        assert listed == row["paths"].split(","), name
        assert 800 <= sum(sizes[path] for path in listed) <= 6000, name
        paths.extend(listed)
    assert len(set(paths))==len(paths)==66
    assert sorted(paths)==sorted(row["rust_path"] for row in rows)
    assert sum(int(row["rust_lines"]) for row in rows)==26519
    return names


def schema():
    directory = tmp / "schema"
    directory.mkdir(exist_ok=True)
    src = Path("shared.lsrk")
    digest = hashlib.sha256(src.read_bytes()).hexdigest()
    assert digest in Path("PLAN.md").read_text()
    shutil.copyfile(src, directory/src.name)
    names, echoes, body = [], [], []
    for block in src.read_text().split("pub record ")[1:]:
        name, fields = block.split(":",1)
        keys = re.findall(r"^\t(\w+): (?:u8|u32|u64|i32|i64)$", fields, re.M)
        assert keys
        names.append(name)
        var = "v"+str(len(names))
        fn = "lb_echo_"+str(len(names))
        echoes.append(f"pub fn {fn}(v: {name}) -> {name}:\n\treturn v")
        fields = ", ".join(f"{key}: {i}" for i,key in enumerate(keys,1))
        body.append(f"\tlet {var}={fn}({name}({fields}))")
        body.extend(f"\tif {var}.{key}!={i}: return false" for i,key in enumerate(keys,1))
    probe = ['from "shared.lsrk" import '+", ".join(names),
             "pub fn lb_schema_probe() -> bool:", *body, "\treturn true"]
    (directory/"echo.lsrk").write_text("\n".join([probe[0],*echoes])+"\n")
    probe.insert(1,'from "echo.lsrk" import '+", ".join("lb_echo_"+str(i) for i in range(1,len(names)+1)))
    (directory/"probe.lsrk").write_text("\n".join(probe)+"\n")
    r = json.loads(run(laser,"build","probe.lsrk","--release","--lean","--static-lib",
                       tmp/"libschema.a","--json",cwd=directory))
    assert r["ok"] and r["modules"]==3
    shutil.copyfile("bands/edges.lsrk",directory/"edges.lsrk")
    tests = [probe[0], 'from "edges.lsrk" import lb_band_pack', *probe[1:],
             "pub fn test_lb_imports() -> bool:", "\tif not lb_schema_probe(): return false",
             "\tlet v=LbBandEdges(left: 3,right: 4)",
             "\treturn lb_band_pack(v)==12884901892"]
    (directory/"check.lsrk").write_text("\n".join(tests)+"\n")
    result = laser_tests("check.lsrk", cwd=directory)
    assert result["passed"]==1 and result["failed"]==0 and len(result["arms"])==3
    wasm = directory/"check.wasm"
    w = json.loads(run(laser,"build","check.lsrk","--target=wasm32","--release","--lean","-o",wasm,"--json",cwd=directory))
    assert w["ok"]
    run("node","oracle/schema.mjs",wasm)
    return dict(imported_records=len(names), roundtrips=len(echoes), sha256=digest,
                passed=result["passed"], arms=result["arms"], wasm_bytes=wasm.stat().st_size)


def dispatch():
    files = ["shared/alignment.lsrk", "shared/test.lsrk", "shared/test.mjs"]
    result = laser_tests(files[1])
    assert result["passed"] == 1 and result["failed"] == 0
    assert result["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
    report = {key: result[key] for key in ("arms", "passed", "failed")}
    report["inputs"] = {p: hashlib.sha256(Path(p).read_bytes()).hexdigest() for p in files}
    for mode, extra in (("release", []), ("forced", ["--force-all-checks"])):
        path = tmp / ("dispatch-" + mode + ".wasm")
        r = json.loads(run(laser, "build", files[1], "--target=wasm32", "--release", "--lean",
                           *extra, "-o", path, "--json"))
        assert r["ok"]
        run("node", files[2], path)
        report[mode] = {key: r[key] for key in ("lean_approved", "lean_total", "checks_emitted", "wasm_bytes")}
    return report


def providers():
    # Import the same owners a consuming crate vendors, once per graph.
    # Public types must have a single definition in the sibling directory.
    directory = tmp / "providers"
    directory.mkdir(exist_ok=True)
    modules = ["block_factory", "block_step", "block_cold"]
    sources = [Path("shared.lsrk"), Path("shared/alignment.lsrk"),
               *sorted(Path("vendor/layout/api/shared").glob("*.lsrk"))]
    for module in modules:
        sources.extend(Path("shared")/(module+suffix) for suffix in (".lsrk", "_tests.lsrk"))
    assert len({p.name for p in sources}) == len(sources)
    for path in sources:
        shutil.copyfile(path, directory/path.name)
    driver = Path("shared/providers.mjs")
    report = {"inputs": {str(p): hashlib.sha256(p.read_bytes()).hexdigest()
                         for p in [*sources, driver]}}
    for module in modules:
        entry = module + "_tests.lsrk"
        result = laser_tests(entry, cwd=directory)
        names = re.findall(r"^pub fn (test_lb_\w+)\(", (directory/entry).read_text(), re.M)
        assert names and result["passed"] == len(names) and result["failed"] == 0
        assert result["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
        evidence = {key: result[key] for key in ("arms", "passed", "failed")}
        for mode, extra in (("release", []), ("forced", ["--force-all-checks"])):
            path = directory / (module + "-" + mode + ".wasm")
            r = json.loads(run(laser, "build", entry, "--target=wasm32", "--release", "--lean",
                               *extra, "-o", path, "--json", cwd=directory))
            assert r["ok"]
            run("node", driver, path, *names)
            evidence[mode] = {key: r[key] for key in
                              ("lean_approved", "lean_total", "checks_emitted", "wasm_bytes")}
        report[module] = evidence
    return report


def production_paths(folder):
    manifest = folder/"SOURCES"
    if manifest.exists():
        return [folder/p.strip() for p in manifest.read_text().splitlines()
                if p.strip() and not p.lstrip().startswith("#")]
    return sorted(p for p in folder.rglob("*.lsrk")
                  if not ({"oracle","tests","vendor","fixtures"} & set(p.parts))
                  and p.stem not in {"test","tests","bench","wasm"}
                  and not p.stem.startswith("test_") and not p.stem.endswith("_tests"))


def ledger():
    """Count only claims made by a file's assigned writer."""
    with open("aggregate.csv") as src:
        rows = {r["rust_path"]:r for r in csv.DictReader(src)}
    with open("GROUPS.tsv") as src:
        groups = list(csv.DictReader(src, delimiter="\t"))
    for group in groups:
        for name in group["paths"].split(","):
            rows[name].update(status="untouched",rung="0",k_paths="",
                              notes=group["group"]+" group. Rust owns the file.")
    inputs = []
    for group in groups:
        path = Path("coverage.csv") if group["group"]=="geometry" else Path(group["group"])/"coverage.csv"
        if not path.is_file():
            continue
        inputs.append(str(path))
        owned = set(group["paths"].split(","))
        with path.open() as src:
            seen = set()
            for row in csv.DictReader(src):
                name = row["rust_path"]
                assert name in owned and name not in seen,(name,path)
                assert rows[name]["rust_lines"]==row["rust_lines"], name
                seen.add(name)
                rows[name] = row
            if path==Path("coverage.csv"):
                assert seen==owned
    with (tmp/"aggregate.csv").open("w") as dst:
        output = csv.DictWriter(dst,fieldnames=next(iter(rows.values())).keys(),lineterminator="\n")
        output.writeheader()
        output.writerows(rows.values())
    summary = {}
    for row in rows.values():
        key = row["rung"]+" "+row["status"]
        level = summary.setdefault(key,dict(files=0,lines=0))
        level["files"] += 1
        level["lines"] += int(row["rust_lines"])
    return dict(inputs=inputs,reported=dict(sorted(summary.items())))


def exercise(folder):
    name = folder.name
    log = name+"-group.log"
    # Run each writer in its own disposable checkout. Its cache directory
    # is already per group. Publish only after the root input hash holds.
    with tempfile.TemporaryDirectory(dir=tmp) as work:
        root = Path(work)/"block"
        def skip(base, files):
            return [f for f in files if f in (".git","__pycache__") or (Path(base)/f).resolve()==tmp]
        shutil.copytree(".", root, ignore=skip)
        report = tmp/(name+"-evidence.json")
        report.unlink(missing_ok=True)
        produced = root/name/"evidence.json"
        produced.unlink(missing_ok=True)
        run("./check.sh", cwd=root/name, log=log)
        assert produced.is_file(), name
        shutil.copyfile(produced,report)
    return hashlib.sha256(report.read_bytes()).hexdigest()


def check_writers(groups):
    pending=[Path(g) for g in groups if Path(g,"check.sh").is_file()]
    jobs=int(os.environ.get("BLOCK_CHECK_JOBS","1"))
    assert 1<=jobs<=4
    checked,failures={},[]
    with ThreadPoolExecutor(max_workers=jobs) as pool:
        runs=[(p.name,pool.submit(exercise,p)) for p in pending]
        for name,future in runs:
            try:
                checked[name]=future.result()
            except (OSError, RuntimeError, AssertionError) as error:
                failures.append(name)
                print(name, "group check failed", error, flush=True)
    return checked,failures


def combined(check_groups=False):
    groups = assigned()
    sources = ["vendor/layout/api/shared.lsrk", *units, "vendor/layout/unit/distribution.lsrk",
               *(f"vendor/base/{base_snapshot}/"+name for name in ("table.lsrk","text.lsrk","libm/remainder.lsrk")), *length_math]
    sources += ["vendor/layout/api/core/"+name+".lsrk" for name in
                ("budget","ratio","types","host","lib","pages","marks","radix","dense","slots","retire","loans","map")]
    for part in ("lengths","text","lists","tree","graph","scene","views","leaf","observe","jobs","txn"):
        folder = Path("vendor/layout/api")/part
        sources += [str(folder/name) for name in (folder/"SOURCES").read_text().splitlines()
                    if name and not name.startswith("vendor/")]
    sources += ["vendor/layout/api/projection.lsrk", "vendor/layout/api/boundary.lsrk","vendor/layout/api/observation.lsrk","vendor/layout/api/work.lsrk","vendor/layout/api/journal.lsrk","vendor/layout/api/roots.lsrk","vendor/layout/api/shaping.lsrk","vendor/layout/api/cold.lsrk"]
    sources += ["vendor/text/tables/"+name+".lsrk" for name in
                ("gen_lb","gen_bidi","gen_grapheme","gen_script","trie","lb","bidi","grapheme","script")]
    sources += ["vendor/text/engine/shared.lsrk"]
    sources += ["vendor/text/engine/core/"+name+".lsrk" for name in
                ("work","pages","grapheme","linebreak","parts","retire","scan")]
    flow = Path("vendor/text/engine/flow")
    for manifest in ("join.txt","native.txt"):
        sources += [str(flow/name.strip()) for name in (flow/manifest).read_text().splitlines()
                    if name.strip() and not name.startswith("#")]
    for group in ("bidi","itemize","prepare","selection","paint","walk","edit"):
        folder = Path("vendor/text/engine")/group
        sources += [str(folder/name.strip()) for name in (folder/"join.txt").read_text().splitlines()
                    if name.strip() and not name.startswith("#")]
    sources.extend(["shared.lsrk","shared/alignment.lsrk"])
    included = {}
    checked,failures = check_writers(groups) if check_groups else ({},[])
    for name in ["bands", *groups]:
        folder = Path(name)
        paths = production_paths(folder)
        if not paths:
            continue
        for p in paths:
            assert p.is_file() and p.suffix==".lsrk" and p.resolve().is_relative_to(folder.resolve()), p
        included[name] = list(map(str,paths))
        sources.extend(included[name])
    assert included["bands"]==production[len(units)+1:]
    sources.extend(["geometry/oracle/wire.lsrk","geometry/oracle/sizing.lsrk","geometry/oracle/values.lsrk","geometry/oracle/frame.lsrk"])
    assert len(sources)==len(set(sources))
    (tmp/"combined").mkdir(exist_ok=True)
    combined = tmp/"combined.lsrk"
    text=join(sources)
    # Diagnose missing dependencies before lowering the assembled source.
    bare=re.sub(r"//.*", "", text)
    called=set(re.findall(r"\b((?:lb_|la_|te_|tt_|lu_|base_|Lb[A-Z]|La[A-Z]|Te[A-Z]|Lu[A-Z])\w+)\s*\(",bare))
    defined=set(re.findall(r"^(?:pub )?(?:fn|record|sum|owner|const) +(\w+)",bare,re.M))
    assert not called-defined, sorted(called-defined)
    combined.write_text(text)
    r = json.loads(run(laser,"build",combined,"--release","--lean",
                       "--owner","LbBands","--emit-abi",tmp/"combined","--static-lib",tmp/"libcombined.a","--json"))
    assert r["verification_mode"]=="lean4"
    if failures:
        raise RuntimeError("Failed group checks in plan order: "+", ".join(failures))
    return dict(assigned_groups=len(groups), production=included, group_checks=list(checked),
                group_report_sha256=checked, sources=sources, coverage=ledger(),
                sha256=hashlib.sha256(combined.read_bytes()).hexdigest(),
                lean_ir=r["lean_ir"], checks_emitted=r["checks_emitted"])
