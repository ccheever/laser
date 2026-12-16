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
        ledger=src/"coverage.csv" if name=="lead" else src/name/"coverage.csv"
        with ledger.open() as f:
            rows=[r["rust_path"] for r in csv.DictReader(f)]
        assert sorted(rows)==sorted(item["paths"].split(",")),name
    assert len(paths)==94
    return [r["group"] for r in entries if r["group"]!="lead" and r["state"]!="open"]

def ledgers():
    groups()
    return [src/"coverage.csv",*sorted(src.glob("*/coverage.csv"))]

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
    files=list(lead)
    for name in groups():
        if name=="fonts":
            files.extend(["vendor/base/fields","vendor/base/radix","vendor/base/ascii","vendor/base/number"])
        files.extend(sources(name))
    return files

# The crate's published K (shared/, ../EXPORTS.md): every unit that joins
# types.lsrk joins these first, once.
SHARED=["shared/style", "shared/journal"]

def k_source(stem, private=False):
    """One file's K. types.lsrk comes after the shared K it uses. A shared
    `pub fn` is a global symbol in native code, so a second unit linked
    beside one that already holds the shared K takes it private: no `pub`
    on its functions and no ABI export."""
    text=(src/(stem+".lsrk")).read_text()
    if stem=="types":
        shared="".join((src/(s+".lsrk")).read_text() for s in SHARED)
        if private:
            shared=re.sub(r"^@export_abi\n","",shared,flags=re.M)
            shared=re.sub(r"^pub fn ","fn ",shared,flags=re.M)
        text=shared+text
    return text

def join(files, previous=""):
    declared={name:"previous join" for name in re.findall(
        r"^(?:pub )?(?:fn|const|record|sum|owner)\s+(\w+)",previous,re.M)}
    pieces=[]
    expanded=[]
    for stem in files:
        if stem=="types" and "pub record CoreStyleValue:" not in previous:
            expanded+=[s for s in SHARED if s not in files and s not in expanded]
        expanded.append(stem)
    for stem in expanded:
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
                if not re.match(r'^from "(?:fields|radix)\.lsrk" import ',line):
                    raise ValueError(f"{stem}.lsrk:{lineno} unexpected import {line}")
                continue
            pieces.append(line)
    body="\n".join(pieces)+"\n"
    code=re.sub(r'//[^\n]*|b"(?:[^"\\]|\\.)*"',"",body)
    missing=set(re.findall(r"(?<![.\w])(core_\w+)\(",code))-declared.keys()
    if missing:
        raise ValueError("unresolved K helpers "+", ".join(sorted(missing)))
    return body

def diagnosis(unit, raw):
    # The module also contains methods. Function numbers need not
    # agree with a count of the free functions.
    try:
        data=json.loads(raw)
    except ValueError:
        return raw[-1800:]
    symbols={item["fn_id"]:item["fn"] for item in data.get("certification_details",[])
             if "fn_id" in item and "fn" in item}
    lines=[]
    for msg in data.get("certification_errors",[]):
        hit=re.search(r"function (\d+)",msg)
        if hit and int(hit[1]) in symbols:
            msg+=" ("+symbols[int(hit[1])]+")"
        lines.append(msg)
    if not lines:
        check=subprocess.run([os.environ["LASER"],"check",str(unit)],capture_output=True,text=True)
        lines.append((check.stdout+check.stderr)[:2000])
    return "\n".join(lines)

if __name__=="__main__":
    work=Path(tempfile.mkdtemp(prefix="joined.",dir=os.environ["TMPDIR"]))
    files=production()
    print(work,*files)
    unit=work/"joined.lsrk"
    unit.write_text(join(files))
    laser=os.environ["LASER"]
    # `./check.sh build`: the whole crate's K joined, verified with Lean and
    # built for each target. No test and no Rust build.
    for target in ["native64","wasm32"]:
        r=subprocess.run([laser,"verify",unit,"--target="+target,"--lean","--json"],cwd=work,stdout=subprocess.PIPE,text=True)
        if r.returncode:
            raise SystemExit(target+": "+diagnosis(unit,r.stdout))
        approval=json.loads(r.stdout)
        assert approval["ok"] and approval["lean_certify_ok"],target
        print(target,approval["lean_approved_sites"],"of",approval["lean_total_sites"],"approved",flush=True)
        output=["--emit-abi","native"] if target=="native64" else ["-o","joined.wasm"]
        subprocess.run([laser,"build",unit,"--target="+target,"--release","--lean",*output],cwd=work,check=True)
    print("joined build passed on native64 and wasm32",flush=True)
