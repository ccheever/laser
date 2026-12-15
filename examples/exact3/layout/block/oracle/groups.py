"""Check the assignment, frozen schema and native production link together."""
import csv
import hashlib
import json
from pathlib import Path
import re
import shutil

from run import join, laser, production, run, tmp, units


def assigned():
    with open("coverage.csv") as src:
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
    names, body = [], []
    for block in src.read_text().split("pub record ")[1:]:
        name, fields = block.split(":",1)
        keys = re.findall(r"^\t(\w+): (?:u8|u32|u64|i32|i64)$", fields, re.M)
        assert keys
        names.append(name)
        var = "v"+str(len(names))
        body.append(f"\tlet {var}={name}("+", ".join(k+": 1" for k in keys)+")")
        body.extend(f"\tif {var}.{key}!=1: return false" for key in keys)
    probe = ['from "shared.lsrk" import '+", ".join(names),
             "pub fn lb_schema_probe() -> bool:", *body, "\treturn true"]
    (directory/"probe.lsrk").write_text("\n".join(probe)+"\n")
    r = json.loads(run(laser,"build","probe.lsrk","--release","--lean","--static-lib",
                       tmp/"libschema.a","--json",cwd=directory))
    assert r["ok"] and r["modules"]==2
    shutil.copyfile("bands/edges.lsrk",directory/"edges.lsrk")
    tests = [probe[0], 'from "edges.lsrk" import lb_band_pack', *probe[1:],
             "pub fn test_lb_imports() -> bool:", "\tif not lb_schema_probe(): return false",
             "\tlet v=LbBandEdges(left: 3,right: 4)",
             "\treturn lb_band_pack(left: v.left,right: v.right)==12884901892"]
    (directory/"check.lsrk").write_text("\n".join(tests)+"\n")
    result = json.loads(run(laser,"test","check.lsrk","--json",cwd=directory))
    assert result["passed"]==1 and result["failed"]==0 and len(result["arms"])==3
    return dict(imported_records=len(names), sha256=digest, passed=result["passed"], arms=result["arms"])


def production_paths(folder):
    manifest = folder/"SOURCES"
    if manifest.exists():
        return [folder/p.strip() for p in manifest.read_text().splitlines()
                if p.strip() and not p.lstrip().startswith("#")]
    return sorted(p for p in folder.rglob("*.lsrk")
                  if not ({"oracle","tests","vendor","fixtures"} & set(p.parts))
                  and p.stem not in {"test","tests","bench","wasm"}
                  and not p.stem.startswith("test_") and not p.stem.endswith("_tests"))


def combined(check_groups=False):
    groups = assigned()
    sources = ["vendor/layout/api/shared.lsrk", *units, "vendor/layout/unit/distribution.lsrk",
               "vendor/base/002/table.lsrk","vendor/base/003/text.lsrk"]
    sources += ["vendor/layout/api/core/"+name+".lsrk" for name in
                ("budget","ratio","types","host","lib","pages","marks","radix","dense","slots","retire","loans","map")]
    for part in ("lengths","text","lists","tree","graph","scene","views","leaf"):
        folder = Path("vendor/layout/api")/part
        sources += [str(folder/name) for name in (folder/"SOURCES").read_text().splitlines()
                    if name and not name.startswith("vendor/")]
    sources += ["vendor/text/tables/"+name+".lsrk" for name in
                ("gen_lb","gen_bidi","gen_grapheme","gen_script","trie","lb","bidi","grapheme","script")]
    sources += ["vendor/text/engine/shared.lsrk"]
    sources += ["vendor/text/engine/core/"+name+".lsrk" for name in
                ("work","pages","grapheme","linebreak","parts","retire","scan")]
    sources.append("shared.lsrk")
    included, checked = {}, []
    for name in ["bands", *groups]:
        folder = Path(name)
        paths = production_paths(folder)
        if check_groups and (folder/"check.sh").exists():
            run("./check.sh", cwd=folder, log=name+"-group.log")
            checked.append(name)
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
    return dict(assigned_groups=len(groups), production=included, group_checks=checked, sources=sources,
                sha256=hashlib.sha256(combined.read_bytes()).hexdigest(),
                lean_ir=r["lean_ir"], checks_emitted=r["checks_emitted"])
