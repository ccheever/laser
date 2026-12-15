"""Assemble the production crate with no dependency on the Rust checkout."""
import csv, json, os, re, subprocess, tempfile
from pathlib import Path

src=Path(__file__).resolve().parents[1]
lead=["types","vendor/base/text","lead/table_work","lead/action_bits","lead/action",
      "lead/column","lead/slot","lead/window2d","lead/window_storage"]

def groups():
    entries=list(csv.DictReader((src/"GROUPS.tsv").open(),delimiter="\t"))
    paths=set()
    seen=set()
    for item in entries:
        name=item["group"]
        assert re.fullmatch("[a-z0-9_]+",name) and name not in seen,name
        needs=set(item["needs"].split(","))-{"-"}
        assert needs<=seen,(name,needs-seen)
        seen.add(name)
        for path in item["paths"].split(","):
            assert path not in paths,path
            paths.add(path)
    assert paths=={row["rust_path"] for row in csv.DictReader((src/"coverage.csv").open())}
    return [r["group"] for r in entries if r["group"]!="lead" and (src/r["group"]).is_dir()]

def sources(group):
    folder=src/group
    manifest=folder/"join.txt"
    if manifest.exists():
        paths=[folder/p.strip() for p in manifest.read_text().splitlines() if p.strip() and not p.startswith("#")]
    else:
        paths=[p for p in sorted(folder.glob("*.lsrk")) if not re.search(r"(^test_|_tests?\.lsrk$|^tests\.lsrk$)",p.name)]
    for p in paths:
        assert p.suffix==".lsrk" and folder in p.resolve().parents and p.is_file(),p
    return [str(p.relative_to(src).with_suffix("")) for p in paths]

def production():
    return lead+[p for group in groups() for p in sources(group)]

def join(files, previous=""):
    declared={name:"previous join" for name in re.findall(
        r"^(?:pub )?(?:fn|const|record|sum|owner)\s+(\w+)",previous,re.M)}
    pieces=[]
    for stem in files:
        text=(src/(stem+".lsrk")).read_text().rstrip()+"\n"
        for lineno,line in enumerate(text.splitlines(),1):
            ident=re.match(r"^(?:pub )?(?:fn|const|record|sum|owner)\s+(\w+)",line)
            if ident:
                name=ident[1]
                site=f"{stem}.lsrk:{lineno}"
                if name in declared:
                    raise ValueError(f"{site} duplicates {name} from {declared[name]}")
                declared[name]=site
            if line.startswith("from "):
                if not re.match(r'^from "fields\.lsrk" import ',line):
                    raise ValueError(f"{stem}.lsrk:{lineno} unexpected import {line}")
                continue
            pieces.append(line)
    body="\n".join(pieces)+"\n"
    code=re.sub(r'//[^\n]*|b"(?:[^"\\]|\\.)*"',"",body)
    missing=set(re.findall(r"(?<![.\w])(core_\w+)\(",code))-declared.keys()
    if missing:
        raise ValueError("unresolved K helpers "+", ".join(sorted(missing)))
    return body

if __name__=="__main__":
    work=Path(tempfile.mkdtemp(prefix="joined.",dir=os.environ["TMPDIR"]))
    files=production()
    print(work,*files)
    unit=work/"joined.lsrk"
    unit.write_text(join(files))
    laser=os.environ["LASER"]
    raw=subprocess.check_output([laser,"verify",unit,"--target=native64","--lean","--json"],cwd=work)
    approval=json.loads(raw)
    assert approval["ok"] and approval["lean_certify_ok"]
    print(approval["lean_approved_sites"],"of",approval["lean_total_sites"],"approved")
    subprocess.run([laser,"build",unit,"--target=native64","--release","--lean","--emit-abi","native"],cwd=work,check=True)
