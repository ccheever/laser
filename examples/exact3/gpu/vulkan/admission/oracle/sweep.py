"""Relink a C replay driver. Limit every kmutate invocation to 40 faults."""
import csv, json, os, re, struct, shutil, runpy
from history import previous, current, corpus, sha
from pathlib import Path

def chunks(name,source):
    if name!="draw.lsrk":
        yield "",source,"",None
        return
    faults=runpy.run_path(shutil.which("kmutate"))["faults"]
    start=0
    count=0
    for m in re.finditer(r".*\n",source):
        if len(faults(source[start:m.end()]))>40:
            part=source[start:m.start()]
            n=len(faults(part))
            assert 0<n<=40
            count+=n
            yield source[:start],part,source[m.start():],n
            start=m.start()
    n=len(faults(source[start:]))
    assert 0<n<=40 and count+n==len(faults(source))
    yield source[:start],source[start:],"",n

def write_cases(path,entries,lines):
    with path.open("wb") as stream:
        for line in lines.splitlines():
            name,x,y,result=json.loads(line)
            assert len(x)==len(y)
            stream.write(struct.pack(f"=III{2*len(x)}Q",entries.index(name),len(x),result,*x,*y))

def sweep(g,files,prefix,entries,imports,only=None):
    s=g.S
    folder=s/"sweep"
    folder.mkdir(exist_ok=True)
    (folder/"prefix").write_text(imports+prefix+"\n")
    for module in re.findall(r'^from "([^"]+)" import',imports,re.M):
        shutil.copyfile(s/module,folder/module)
    guards=(s/"work/oracle/guards.lsrk").read_text()
    (folder/"guards").write_text("\n"+guards.replace("pub fn test_", "@export_abi\npub fn test_"))
    for name in files: (folder/name).write_text(Path(name).read_text()+"\n")
    lines=Path("oracle/expanded").read_bytes()+Path("oracle/refusals").read_bytes()
    write_cases(s/"cases.bin",entries,lines)
    functions=','.join('laser_'+n for n in entries)
    n=max(len(json.loads(line)[1]) for line in lines.splitlines())
    tests=re.findall(r'pub fn (test_\w+)',guards)
    prototypes='\n'.join('uint32_t laser_'+fn+'(bool *);' for fn in tests)
    checks='\n'.join('if(laser_'+fn+'(&ok)||!ok)return 2;' for fn in tests)
    header=f"#define WORDS {n}\n{prototypes}\ncheck entries[]={{ {functions} }};\nint guards(void){{bool ok;\n{checks}\nreturn 0;}}\n"
    (s/"dispatch.h").write_text(header)
    g.run(["cc","-ffp-contract=off","-I",s/"abi","-I",s,"-c","oracle/driver.c","-o",s/"driver.o"],"driver")
    init='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    results={}
    for name in files:
        if only and name not in only: continue
        old=previous(name)
        if old:
            print("unchanged sweep",name,old["inputs"]["compiler"],flush=True)
            results[name]=old
            continue
        if g.mode!="record":
            raise ValueError(f"{name} sweep inputs differ from committed evidence")
        inputs=current(name)
        fast=corpus(name)
        assert fast
        write_cases(s/"fast.bin",entries,fast)
        order=' '.join("before "+f+" after" if f==name else f for f in files)
        build=('(cat prefix; sed "/^from /d" '+order+' guards) > check.lsrk && '+
               '"$LASER" build check.lsrk --dev --lean --static-lib libcheck.a && '+
               'cc "$S/driver.o" libcheck.a -lm -o check-bin')
        short=init+build+' && ./check-bin fast < "$S/fast.bin"'
        full=init+'{ test -x check-bin || { '+build+'; }; } && ./check-bin < "$S/cases.bin"'
        rows=[]
        batches=[]
        source=(folder/name).read_text()
        for i,(before,part,after,want) in enumerate(chunks(name,source)):
            for key,body in [("before",before),(name,part),("after",after)]: (folder/key).write_text(body)
            dest=s/(name+str(i)+".tsv")
            dest.unlink(missing_ok=True)
            out=g.run(["kmutate",folder/name,"--root",folder,"--fast",short,"--run",full,"--max","40",
                       "--jobs","2","--timeout","90","--out",dest],"mutate-"+name+str(i),(0,1))
            batch=list(csv.DictReader(dest.open(),delimiter="\t"))
            assert batch and (want is None or len(batch)==want)
            for r in batch: r["line"]=str(int(r["line"])+before.count("\n"))
            rows+=batch
            batches.append(dict(first=1+before.count("\n"),count=len(batch),log=out.splitlines()[:3]))
        (folder/name).write_text(source)
        bad=[r for r in rows if r["result"]!="refused"]
        assert rows and all(r['result']=='SURVIVED' for r in bad),bad
        results[name]=dict(inputs=inputs,total=len(rows),refused=len(rows)-len(bad),survivors=bad,
                           faults=[[r[k] for k in ("line","class","was","became","result")] for r in rows],
                           batches=batches,fast=short,run=full,dispatch=sha(header.encode()),
                           all_vectors=sha(lines),all_guards=sha(guards.encode()))
        (s/(name+".json")).write_text(json.dumps(results[name],indent=2))
    return results
