from run import *
from traces import clean,capable

def collect(label,link):
    folder=tmp/(label+"-acceptances")
    folder.mkdir(exist_ok=True)
    for f in folder.iterdir():
        if f.is_file():f.unlink()
    root=clean(label)
    with (root/"tests/bounded_runs/checks.rs").open("a") as out:
        out.write("\n"+Path("bounds/oracle/acceptances.rs").read_text())
    env={"BLOCK_ACCEPTANCES":str(folder)}
    if link:env["RUSTFLAGS"]=f"--extern lb_native={link}/liblb_native.rlib -L dependency={link}"
    data=run("cargo","test",*flags,"--release","--target-dir",tmp/("target-"+label),"-p","exact-layout-block",
        "--test","bounded_runs","--","--exact","checks::compare_acceptances","--test-threads=1","--nocapture",
        env=env,cwd=tmp/label,log=label+"-acceptances.log")
    assert b"1 passed" in data and len(list(folder.iterdir()))==250
    return folder

def compare(link):
    if not capable():return {"skipped":"arm64 macOS fixture"}
    a=collect("reference",None)
    b=collect("parity",link)
    return check(a,b)

def check(a,b):
    assert {p.name for p in a.iterdir()}=={p.name for p in b.iterdir()}
    cross=[]
    changes={}
    sig=hashlib.sha256()
    for path in sorted(a.iterdir()):
        left=path.read_bytes()
        right=(b/path.name).read_bytes()
        if left!=right:cross.append(path.name)
        sig.update(path.name.encode()+b"\0"+hashlib.sha256(left).digest())
        if "-step." in path.name and path.suffix!=".charges":
            whole=(a/path.name.replace("-step.","-whole.")).read_bytes()
            if left!=whole:
                changes[path.name]=dict(step=len(left),whole=len(whole),step_sha256=hashlib.sha256(left).hexdigest(),
                      whole_sha256=hashlib.sha256(whole).hexdigest(),first_difference=next((i for i,(x,y) in enumerate(zip(left,whole)) if x!=y),min(len(left),len(whole))))
    print("Differences across builds",cross[:25],"of",len(cross),flush=True)
    print("Rust budget differences",list(changes),flush=True)
    assert not cross,cross[:10]
    return dict(drives=50,accepted=100,files=250,sha256=sig.hexdigest(),stock_budget_differences=changes)
