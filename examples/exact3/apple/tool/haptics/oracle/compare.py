from pathlib import Path
import os,shutil,subprocess as sp,json,re,sys
def compare(work,root,run,bench):
    project=work/"compare"
    (project/"src").mkdir(parents=True,exist_ok=True)
    for name in ["Cargo.toml","Cargo.lock"]:
        shutil.copyfile("oracle/"+name,project/name)
    shutil.copyfile("oracle/compare.rs",project/"src/main.rs")
    shutil.copyfile(root/"apple/tool/src/build/ahap.rs",project/"src/ahap.rs")
    os.environ["AH_WORK"]=str(work)
    log,_=run(["cargo","rustc","--offline","--locked","--release","--message-format=json","--","-L",f"native={work}","-l","static=haptic"],"compare_compile",project)
    binary,=[q["executable"] for q in (json.loads(l) for l in log.splitlines() if l.startswith("{")) if q.get("executable")]
    if not bench:
        out,row=run([binary],"generated")
        print(out,flush=True)
        n,yes,no=map(int,out.split())
        assert yes+no==n and n>=1000000
        row.update(generated=n,accepted=yes,refused=no)
        return
    samples=[]
    for i in range(7):
        sample={}
        for side in (["rust","k"] if i%2==0 else ["k","rust"]):
            flag="-l" if sys.platform=="darwin" else "-v"
            cmd=[str(Path(shutil.which("env")).parent/"time"),flag,binary,side]
            out,_=run(cmd,"sample")
            ns,count=map(int,out.splitlines()[0].split())
            rss=int(re.search(r"(\d+)\s+maximum resident set size|Maximum resident set size \(kbytes\): (\d+)",out,re.I)[1 if flag=="-l" else 2])
            sample[side]={"ns":ns,"count":count,"rss_bytes":rss if flag=="-l" else rss*1024}
        print(sample,flush=True)
        samples.append(sample)
    (work/"baseline.json").write_text(json.dumps(samples,indent=2)+"\n")
    noise(binary,work)
    out,_=run([binary,"scale"],"scale")
    print(out,flush=True)
    rows=[]
    for line in out.splitlines():
        kind,n,size,result,ns=line.split(maxsplit=4)
        rust,k=ns.split("] [")
        rows.append(dict(kind=kind,n=int(n),input_bytes=int(size),answer_bytes=int(result),
                         rust_ns=json.loads(rust+"]"),k_ns=json.loads("["+k)))
    assert len(rows)==9
    (work/"scaling.json").write_text(json.dumps(dict(compiler_pin=os.environ["K_PIN"],samples=rows),indent=2)+"\n")

def noise(binary,work):
    # Time a second pairing of the same optimized Rust program to show host variation.
    pairs=[]
    for _ in range(7):
        pair=[]
        for _ in range(2):
            ns,count=map(int,sp.check_output([binary,"rust"],text=True).split())
            assert count==20000
            pair.append(ns)
        pairs.append(pair)
    (work/"noise.json").write_text(json.dumps(pairs,indent=2)+"\n")
    print("Rust/Rust noise pairs in ns",pairs,flush=True)
