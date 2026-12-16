"""Portable Rust source checks and independent behavioral faults in temporary copies."""
from pathlib import Path
import json,os,re,shutil,subprocess,sys

def vendor():
    # Match the format discriminants used by the reference to the pin.
    types=Path(os.environ["RUST_TREE"])/"gpu/device/src/types.rs"
    decl=re.search(r"variants!\(Format \{ (.*?) \}\);",types.read_text())[1]
    source=Path("oracle/reference.rs").read_text()
    names=re.search(r"enum Format \{([^}]+)\}",source)[1]
    names=[s.strip() for s in names.split(",") if s.strip()]
    assert decl.split(", ")==[f"{name}={i}" for i,name in enumerate(names)]
    sampled=re.search(r"let formats = \[([^\]]+)\]",source)[1]
    assert [s.strip() for s in sampled.split(",") if s.strip()]==names
    print("reference formats",len(names),flush=True)
    roots=Path("../../../base/snapshot")
    if not roots.is_dir() and Path(os.environ["CARGO_TARGET_DIR"]).name=="group_surfaces":
        # The parent's isolated group copy contains only gpu/metal.
        print("base snapshot verification belongs to the parent checkout",flush=True)
        return
    latest=max((p for p in roots.iterdir() if p.name.isdigit()),key=lambda p:int(p.name))
    for leaf in ("digest.lsrk","libm/integral.lsrk"):
        copy=Path("../vendor/base/007")/leaf
        assert copy.read_bytes()==(latest/leaf).read_bytes(),copy
        print(copy,"matches snapshot",latest.name,flush=True)

def prepare(key):
    work=Path(os.environ['TMPDIR'])/key
    root=work/'metal'
    if root.exists(): shutil.rmtree(root)
    # Only stage the files the fast runner imports. It still reads all
    # the actual K providers, the committed vectors and the test source.
    from slots import providers
    folder=root/'surfaces'
    folder.mkdir(parents=True)
    for item in providers+['oracle/'+f for f in ('slots.py','fast.py','slots.lsrk','replay.lsrk','vectors')]+['../oracle/test_report.py']:
        dest=folder/item
        dest.parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(item,dest)
    return folder

def attempt(folder,mode,expected=None):
    result=subprocess.run([sys.executable,"oracle/fast.py",mode],cwd=folder,
        env=dict(os.environ,TMPDIR=str(folder.parent.parent)),
        text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if expected is None:
        if result.returncode: raise RuntimeError(result.stdout[:1800])
        return
    match=re.search(r"Error: (test_\w+)",result.stdout)
    if not result.returncode or not match or not match[1].startswith(expected):
        raise RuntimeError((expected,result.stdout[:1600]))
    return match[1]

def guards():
    folder=prepare('audit-guards')
    p=folder/'../shared/gm_surface.lsrk'
    original=p.read_text()
    attempt(folder,'slots')
    refused={}
    for key,old,new,case in [
        ('M6','state.width!=width or state.height!=height','state.width!=width and state.height!=height','resize_misses'),
        ('M7','if pending: return fits','if pending: return true','fits_pending')]:
        assert original.count(old)==1
        p.write_text(original.replace(old,new))
        refused[key]=attempt(folder,'slots','test_gm_surfaces_'+case)
    p.write_text(original)
    print("shared mutations refused",refused,flush=True)
    path=Path('evidence.json')
    data=json.loads(path.read_text())
    data["rung2"]["audit_faults"]=refused
    data["commands"].append(dict(command="python3 oracle/audit.py guards",exit=0))
    path.write_text(json.dumps(data,indent=2)+"\n")

if __name__=='__main__':
    {'guards':guards,'vendor':vendor}[sys.argv[1]]()


def seeded():
    """Run each changed surface fault once against the current fixed replay."""
    import spec
    folder=prepare('audit-seeded')
    attempt(folder,'replay')
    p=folder/'gm_surfaces.lsrk'
    original=p.read_text()
    results={}
    for old,new in spec.faults:
        assert original.count(old)==1,old
        p.write_text(original.replace(old,new))
        key=old+" -> "+new
        results[key]=attempt(folder,'replay','test_')
        print(key,results[key],flush=True)
    p.write_text(original)
    return results
