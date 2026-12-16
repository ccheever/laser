"""Fingerprint both mutation stages and verify results against the live checkout."""
from pathlib import Path
from collections import Counter
import csv,hashlib,json,os,sys

def sha(data): return hashlib.sha256(data).hexdigest()
def encode(value): return json.dumps(value,sort_keys=True,separators=(",",":")).encode()
def key(root,files,mode,pin):
    def digest(paths):
        return sha(encode({str(p.relative_to(root)):sha(p.read_bytes()) for p in paths if p.is_file()}))
    oracle=root/"oracle"
    inputs=dict(compiler=pin,command="./check.sh "+mode,
        fast=["./check.sh fast "+str(Path(name).with_suffix("")) for name in files],
        source={name:sha((root/name).read_bytes()) for name in files},
        modules=digest(root.glob("*.lsrk")),
        vendor=digest((root/"vendor").rglob("*")),
        vectors=digest(oracle.glob("*.txt")),
        tests=digest(list(oracle.glob("*.lsrk"))+list(oracle.glob("*.mjs"))+
            [root/"check.sh",root/"assemble.py",oracle/"mutations.sh"]+
            [oracle/(name+".py") for name in ("native","fast","sweep","meta","builds","replay","ownership","generated")]))
    if mode.startswith("shared-sweep"):
        inputs["shared"]=digest(list((root/"shared").glob("*.lsrk"))+
            [oracle/"core_shapes.py",oracle/"published.py"])
    return dict(inputs,sha256=sha(encode(inputs)))

campaigns={
    "mutation-manifest":("mutations",{"sweep":"data codec evolve","sweep small":"assets attributes development list bindings calls dispatch kinds types"}),
    "shared-mutations":("shared-mutations",{"shared-sweep all":"shared/gdr_construct shared/gdr_core"}),
}

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))

def identity(row):
    return tuple(row[k] for k in ("file","line","was","became"))

def verify(folder=None):
    root=Path.cwd()
    oracle=root/"oracle"
    total=Counter()
    survived=Counter()
    for manifest,(table,groups) in campaigns.items():
        result=oracle/(table+".tsv")
        if folder:
            lines=[]
            for names in groups.values():
                for name in names.split():
                    raw=(folder/(Path(name).name+".tsv")).read_text().splitlines()
                    if lines: assert raw[0]==lines[0]
                    lines.extend(raw[1:] if lines else raw)
            result.write_text("\n".join(lines)+"\n")
        sample=rows(result)
        seen=set()
        report=[]
        for mode,names in groups.items():
            files=[name+".lsrk" for name in names.split()]
            group=key(root,files,mode,os.environ["K_PIN"])
            counts={}
            for name in files:
                source=(root/name).read_text().splitlines()
                selected=[r for r in sample if r["file"]==name]
                assert len(selected)<=40 and (selected or name=="types.lsrk"),name
                for row in selected:
                    assert source[int(row["line"])-1].strip()==row["source"],row
                    assert row["result"] in ("refused","SURVIVED"),row
                    if row["result"]=="SURVIVED": survived[identity(row)]+=1
                counts[name]=Counter(r["result"] for r in selected)
                total.update(counts[name])
                seen.add(name)
            report.append(dict(group,observed=counts))
        assert all(row["file"] in seen for row in sample)
        output=dict(groups=report,table=result.name,table_sha256=sha(result.read_bytes()))
        path=oracle/(manifest+".json")
        if folder: path.write_text(json.dumps(output,indent=2)+"\n")
        assert json.loads(path.read_text())==output,("stale mutation evidence",path)
    reasons=rows(root/"mutation-survivors.tsv")
    assert all(r["reason"].strip() for r in reasons)
    assert survived==Counter(map(identity,reasons)),survived
    print("mutation records verified",dict(total),flush=True)
    return dict(total)

if __name__=="__main__":
    if sys.argv[1]=="verify": verify()
    elif sys.argv[1]=="record": verify(Path(sys.argv[2]))
    else: print(json.dumps(key(Path.cwd(),sys.argv[2:],sys.argv[1],os.environ["K_PIN"]),indent=2))
