"""Retest only the surviving edits. Use tiny arenas to reach allocation failures."""
import csv,hashlib,json,os,shutil
from pathlib import Path as P
import audit
import providers

def limited(name, line, source, case):
    if name=='normalize' and line in ('76','168'):
        owner='left' if line=='76' else 'rows'
        init=f'var {owner}: Arena[WebCssDecl]=arena_new('
        assert source.count(init+'0)')==1
        source=source.replace(init+'0)',init+'1)')
        case=case.replace('dst.as_mut_slice())==8','dst.as_mut_slice())== -4')
    if name=='state' and line=='183':
        init='var left: Arena[u32]=arena_new('
        assert source.count(init+'0)')==1
        source=source.replace(init+'0)',init+'1)')
        case=case.replace('total==2 and s[1]==1','total== -4 and s[1]==0')
    return source,case


def probe(work,name,row,tests):
    folder=work/'production'
    path=folder/(name+'.lsrk')
    source,case=limited(name,row["line"],P(path.name).read_text(),tests)
    (work/"cases.txt").write_text(case)
    copy=source.splitlines(keepends=True)
    at=int(row["line"])-1
    assert copy[at].strip()==row["source"]
    assert row["was"] in copy[at]
    copy[at]=copy[at].replace(row["was"],row["became"].replace("(removed)",""),1)
    previous=audit.GROUPS[name]
    try:
        audit.GROUPS[name]="guard_"+name
        path.write_text(source)
        assert audit.replay(folder,name,work),row
        path.write_text("".join(copy))
        assert not audit.replay(folder,name,work),row
    finally:
        audit.GROUPS[name]=previous
        shutil.copyfile(path.name,path)


def check(base,tests,ledger):
    work=base/"guards"
    folder=work/"production"
    folder.mkdir(parents=True,exist_ok=True)
    stamp=work/"compiler"
    if not stamp.is_file() or stamp.read_text()!=os.environ["K_PIN"]:
        for f in work.glob("*.wasm"):
            f.unlink()
        stamp.write_text(os.environ["K_PIN"])
    providers.stage(work)
    for f in P(".").glob("*.lsrk"):
        shutil.copyfile(f,folder/f.name)
    with P("mutation-survivors.tsv").open() as f:
        reasons={(r["file"],r["line"],r["was"],r["became"]):r["reason"] for r in csv.DictReader(f,delimiter="\t")}
    for name,record in ledger.items():
        for row in record["rows"]:
            if row["result"] not in ("SURVIVED","equivalent","guard-refused"):continue
            key=tuple(row[k] for k in ("file","line","was","became"))
            print("Checking",key,flush=True)
            if key in reasons:
                assert reasons[key]
                row.update(result="equivalent",reason=reasons[key])
                continue
            (work/"cases.txt").write_text(tests)
            previous=audit.GROUPS[name]
            try:
                audit.GROUPS[name]="guard_"+name
                closure=audit.closure(folder,name,work)
            finally:
                audit.GROUPS[name]=previous
            digest=hashlib.sha256(record["inputs"].encode()+P(__file__).read_bytes()+closure.encode())
            if row.get("guard_inputs")!=digest.hexdigest() or row["result"]!="guard-refused":
                probe(work,name,row,tests)
                row.update(result="guard-refused",guard_inputs=digest.hexdigest())
    return ledger


def verify(stage,work,tests):
    path=P("oracle/sweeps.json")
    ledger=check(work,tests,json.loads(path.read_text()))
    assert set(ledger)==set(audit.GROUPS)
    for name,record in ledger.items():
        assert record["inputs"]==stage["mutation_inputs"][name]
        for row in record["rows"]:
            assert row["result"] in ("refused","guard-refused","syntax","equivalent"),row
        stage["kmutate"][name]=record["rows"]
    updated=json.dumps(ledger,indent=2,sort_keys=True)+"\n"
    if updated!=path.read_text():
        path.write_text(updated)
