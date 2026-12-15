"""Compare ordered calls. Counter readings are a separate, isolated workload."""
from run import *
from pathlib import Path
import platform
from collections import Counter
def capable():
    return platform.system()=="Darwin" and platform.machine()=="arm64"

def clean(label):
    root=workspace(label)/"layout/block"
    if label=="parity":
        path=root/"src/bands.rs"
        code=path.read_text()
        code,count=re.subn(r'eprintln!\("lb-native \w+"\);','',code)
        assert count==4
        path.write_text(code)
    for p in (root/"tests").rglob("*.rs"):
        assert p.read_bytes()==(Path(os.environ["RUST_TREE"])/"layout/block"/p.relative_to(root)).read_bytes()
    return root

def capture(label,link):
    folder=tmp/(label+"-checkpoints")
    folder.mkdir(exist_ok=True)
    for p in folder.iterdir():
        if p.is_file():p.unlink()
    root=clean(label)
    p=root/"tests/bounded_runs.rs"
    code=p.read_text()
    put="self.runs.push((cost, site, node));"
    ticket="let shaped = DeterministicShaper::default().shape(&input.request());"
    assert code.count(put)==code.count(ticket)==1
    code=code.replace(put,"""POLLS.with(|v|v.borrow_mut().push((self.runs.len(),match &poll{
            Poll::Done(_)=>1,Poll::Refused(_)=>2,Poll::Yielded=>3,Poll::NeedsShaping(_)=>4
        })));"""+put)
    code=code.replace(ticket,'TICKETS.with(|v|v.borrow_mut().push((self.runs.len(),format!("{ticket:?}"))));'+ticket)
    p.write_text(code+"\n"+Path("bounds/oracle/trace.rs").read_text())
    env={"BLOCK_CHECKPOINTS":str(folder)}
    if link:env["RUSTFLAGS"]=f"--extern lb_native={link}/liblb_native.rlib -L dependency={link}"
    data=run("cargo","test",*flags,"--release","--target-dir",tmp/("target-"+label),"-p","exact-layout-block",
        "--test","bounded_runs","--","--exact","compare_checkpoint_sequences","--test-threads=1","--nocapture",
        env=env,cwd=tmp/label,log=label+"-checkpoints.log")
    assert b"1 passed" in data and len(list(folder.iterdir()))==15
    return folder

def compare(link):
    if not capable():return {"skipped":"Rust bounded_runs is cfg-gated to arm64 macOS"}
    a=capture("reference",None)
    b=capture("parity",link)
    assert {x.name for x in a.iterdir()}=={x.name for x in b.iterdir()}
    results={}
    total=Counter()
    for path in sorted(a.iterdir()):
        left=path.read_bytes()
        right=(b/path.name).read_bytes()
        if left!=right:
            import itertools
            i,l,r=next((i,l,r) for i,(l,r) in enumerate(itertools.zip_longest(left.splitlines(),right.splitlines())) if l!=r)
            raise AssertionError((path.name,i,l,r))
        header,body=left.split(b"\n",1)
        n,second,polls,stop=header.decode().split()
        assert body.count(b"\n")==int(n)
        sites=Counter(x.decode() for x in re.findall(rb"(?m)^([\w.-]+)",body))
        assert sites["start"]==2 and sites["write"]==sites["drop"]==sites["owner-drop"]==1
        total.update(sites)
        results[path.name]=dict(calls=int(n),second=int(second),polls=int(polls),stop=stop,sites=sites,
                                sha256=hashlib.sha256(left).hexdigest())
    for k in ("cancel","reply","retirement","rollback","commit","begin","unmount","release","edit"):assert total[k]>0,k
    return dict(trees=results,sites=total,calls=sum(total.values()))
