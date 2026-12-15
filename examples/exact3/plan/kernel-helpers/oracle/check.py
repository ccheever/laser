from source import library
import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
rust = Path(os.environ["RUST_TREE"]).resolve()
laser = os.environ["LASER"]
evidence = dict(exact3="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
                compiler="dc92ac9bdf9c69cb80b57c2959c232341494323a",
                host=platform.platform(), runs=[])
def run(*args, cwd=work, reject=False):
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    label = " ".join(str(a) for a in args).replace(laser,"$LASER").replace(str(work),"$WORK")
    evidence["runs"].append(dict(command=label, exit=p.returncode))
    if (p.returncode != 0) != reject or (reject and "FAIL test_kh_" not in p.stdout):
        print(p.stdout[-3000:])
        raise RuntimeError(label)
    return p.stdout

def corpus():
    # Keep both the oracle package and its workspace lock untouched.
    ref = work/"stock"
    if not ref.exists():
        shutil.copytree(rust,ref,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    examples=ref/"plan/kernel-helpers/examples"
    examples.mkdir(exist_ok=True)
    for f in [*Path("oracle").glob("*.rs"),Path("oracle/adapter/pack.rs")]:
        shutil.copyfile(f,examples/f.name)
    data=run("cargo","run","--offline","--locked","-q","-p","exact-plan-kernel-helpers","--example","vectors",cwd=ref)
    (work/"vectors.tsv").write_text(data)
    if data!=Path("oracle/vectors.tsv").read_text():
        raise ValueError("Rust results changed, inspect $WORK/vectors.tsv")
    return [line.split("\t") for line in data.splitlines()]

def literal(h):
    return 'b"'+''.join('\\x%02x'%x for x in bytes.fromhex(h))+'"'

def replay(rows):
    tests=[]
    for i,(tag,data,value,expected) in enumerate(rows):
        pre=""
        if tag=="panel":
            n=len(expected)//8
            ids=[int.from_bytes(bytes.fromhex(expected[j:j+8]),"little") for j in range(0,len(expected),8)]
            pre=f'let p={literal(data)}\n\tvar dst: FixedArray[u32,64]=fixed_new()\n\tif kh_panel_sites(p:,edit dst:dst.as_mut_slice())!={n}: return false\n\t'
            for j,x in enumerate(ids):
                pre+=f'if dst[{j}]!={x}: return false\n\t'
            pre+=f'if kh_bound_prop(p:,prop:21)!={str(int(value)>1).lower()}: return false\n\t'
            call='kh_wakelock_bound(p)'
            value=str(bool(int(value)&1)).lower()
        elif tag=="grant":
            call=f"kh_with_grants(bits: 0,s: {literal(data)})"
        else:
            raise ValueError(tag)
        tests.append(f'pub fn test_kh_{tag}_{i}() -> bool:\n\tfacets no_gc, fuel\n\t{pre}return {call}=={value}\n')
    return '\n'.join(tests)

def check():
    rows=corpus()
    src=library()
    (work/"kh.lsrk").write_text(src)
    info=run(laser,"build","kh.lsrk","--release","--lean","--emit-abi","abi","--static-lib","libkh.a")
    approved,total,residual=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',info).groups())
    evidence['lean']=dict(approved=approved,total=total,residual=residual)
    if sys.argv[1:]==["bench"]:
        os.environ["KH_ABI"]=str(work/"abi/kh.rs")
        run("cargo","rustc","--offline","--locked","--release","-p","exact-plan-kernel-helpers","--example","bench","--","-L",str(work),cwd=work/"stock")
        result=run(str(Path(os.environ["CARGO_TARGET_DIR"])/"release/examples/bench"))
        print(result)
        Path("baseline.csv").write_text(result)
        return
    suite=src+'\n'+replay(rows)
    (work/"suite.lsrk").write_text(suite)
    result=run(laser,"test","suite.lsrk")
    print(result,flush=True)
    assert f"{len(rows)}/{len(rows)} passed" in result
    evidence['three_arm']=len(rows)
    for old,new in [('arm=kh_get(p:,t:5,i:r*2+1)','arm=KH_NO'),('p.read_u32_le(next+8)==0','p.read_u32_le(next+8)!=0'),('<<23','<<24'),('<<36','<<35'),('<<29','<<28'),('<<26','<<25'),('b"tabpanel"','b"tabpAnel"'),('prop:KH_PropId_Wakelock','prop:KH_PropId_Accept'),('id:KH_PropId_NavigationBack','id:KH_PropId_NavigationKey')]:
        assert src.count(old)==1,old
        (work/"mutant.lsrk").write_text(suite.replace(old,new,1))
        run(laser,'test','mutant.lsrk',reject=True)
        evidence.setdefault("refused",[]).append(old)
    run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',*[x for i,r in enumerate(rows) for x in ('--wasm-export',f'laser_test_kh_{r[0]}_{i}')])
    evidence['wasm']=int(run('node',str(root/'oracle/wasm.js'),str(len(rows))))
    print(evidence['lean'],evidence['wasm'])
try:
    check()
    evidence['pass']=True
finally:
    if len(sys.argv)==1: Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
