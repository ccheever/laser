"""Portable replay, pinned Rust differential and disposable integration build."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

ROOT = Path.cwd()
TARGET = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
TARGET.mkdir(parents=True, exist_ok=True)
WORK = Path(tempfile.mkdtemp(prefix="cp_display_", dir=TARGET))
os.environ["TMPDIR"] = str(WORK)
LASER = Path(os.environ["LASER"]).resolve()
RUST = Path(os.environ.get("RUST_TREE", Path(os.environ.get("LANE_ROOT", ".")) / "rust")).resolve()
MODE = sys.argv[1:] or ["check"]
E = dict(host=platform.platform(), rungs={str(i): [] for i in range(1,4)})
sources = ["vendor/base/radix.lsrk","vendor/base/text.lsrk","vendor/plan/layout.lsrk",
           "common.lsrk","tier2.lsrk","promotions.lsrk","diagnostic.lsrk","frames.lsrk","scope.lsrk","selection.lsrk","styles.lsrk","grid.lsrk","blocks.lsrk","offsets.lsrk","position.lsrk","entry.lsrk"]


def run(rung, *cmd, cwd=WORK, refusal=False, **info):
    args = list(map(str,cmd))
    env = os.environ.copy()
    if sys.platform == "darwin" and args[:2] == [str(LASER), "test"]:
        # ld64.lld 21 cannot parse the macOS 27 SDK's arm64e.x1 stubs.
        env["CCC_OVERRIDE_OPTIONS"] = "x-fuse-ld=lld"
        info["CCC_OVERRIDE_OPTIONS"] = env["CCC_OVERRIDE_OPTIONS"]
    p = subprocess.run(args,cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    s = p.stdout
    desc = shlex.join(args)
    for k,path in [('BUILD',WORK),('PORT',ROOT),('RUST_TREE',RUST),('TARGET',TARGET),('LASER',LASER)]:
        desc = desc.replace(str(path), '$'+k)
    entry = dict(command=desc,exit=p.returncode,**info)
    if rung:
        E["rungs"][str(rung)].append(entry)
    m = re.search(r'(\d+)/(\d+) (?:sites Lean-certified|CheckIr sites approved by Lean)|LEAN (\d+)/(\d+)',s)
    if m:
        good,total = [int(x) for x in m.groups() if x]
        entry.update(lean_approved=good,lean_residual=total-good)
    elif "Lean CheckIr (no sites)" in s:
        entry.update(lean_approved=0,lean_residual=0)
    m = re.search(r'(\d+)/(\d+) passed',s)
    if m:
        entry.update(passed=int(m[1]),tests=int(m[2]))
    if refusal:
        entry["refused"] = bool(p.returncode and m and int(m[1])<int(m[2]))
    if (not entry['refused'] if refusal else p.returncode!=0):
        print(s[-3000:])
        raise RuntimeError(desc)
    if m or 'lean_approved' in entry:
        print(entry,flush=True)
    return s


def pin(k):
    key = k.upper()+'_PIN'
    if 'KPORT' in os.environ:
        path = Path(os.environ['KPORT'])/(k+'-pin')
        if path.exists():
            return run(0,'cat',path).strip()
    if key in os.environ:
        return os.environ[key]
    return run(0,'git','rev-parse','HEAD',cwd=RUST if k=='exact3' else LASER.parents[2]).strip()


def rust():
    log = run(2,"cargo","build","--offline","--locked","--release","-p","exact-core-plan",
              "--message-format=json",cwd=RUST)
    paths = {}
    deps=set()
    for line in log.splitlines():
        if line.startswith('{'):
            obj=json.loads(line)
            for path in obj.get("filenames",[]):
                if path.endswith((".rlib",".so",".dylib")):
                    deps.add(Path(path).parent)
                    paths[obj["target"]["name"]]=Path(path)
    (WORK/'deps').write_text('\n'.join('-Ldependency='+str(d) for d in sorted(deps)))
    return ['-Clto=thin','-Cpanic=abort','@deps',
            *[f'--extern={k}={paths[k]}' for k in ['exact_core_plan','exact_plan']]]


def join():
    return '\n'.join(f.read_text() for f in [Path(os.environ.get('DISPLAY_TYPES',ROOT.parent/'types.lsrk')), *map(Path,sources)])


def replay(data):
    tests=Path("replay.lsrk").read_text()
    def le(x):
        return int(x).to_bytes(4,"little")
    def words(a):
        return b"".join(le(x) for x in a.split(",") if x)
    ids = b""
    for line in data.splitlines():
        if not line.startswith("carried"):
            op,a,t,res,w,b=line.split("\t")
            a,t,w,b=words(a),bytes.fromhex(t),words(w),bytes.fromhex(b)
            packet=b"".join(map(le,[op,len(a)//4,len(t),res,len(w)//4,len(b)]))+a+t+w+b
            payload="".join(f"\\x{x:02x}" for x in packet)
            tests+=f'\npub fn test_cp_display_{op}_{len(tests)}() -> bool:\n\tfacets fuel\n\treturn cp_display_case(b"{payload}")\n'
            continue
        tag,ident,value = line.split()
        assert tag=="carried"
        ids+=int(ident).to_bytes(4,'little')+bytes([int(value)])
    b = ''.join(f'\\x{x:02x}' for x in ids)
    return tests+f'''
pub fn test_cp_display_carried() -> bool:
	facets fuel
	let ids=b"{b}"
	let n=ids.len/5
	for i in 0..<n:
		if cp_tier2_carried_style(ids.read_u32_le(i*5))!=(ids[i*5+4]==1): return false
	return true
'''


def build(base):
    (WORK/'display.lsrk').write_text(base)
    run(1,LASER,'build','display.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libdisplay.a')


def main():
    E.update(exact3=pin('exact3'),compiler=pin('compiler'),rustc=run(0,'rustc','--version').strip(),
             compiler_sha256=hashlib.sha256(LASER.read_bytes()).hexdigest())
    base=join()
    build(base)
    flags=rust()
    if MODE==['bench']:
        run(0,'rustc','--edition=2024','-O',*flags,'-Lnative=abi','-lstatic=display',
            ROOT/'oracle/bench.rs','-o','bench')
        print(run(0, '/usr/bin/time', '-l' if sys.platform=='darwin' else '-v', './bench'),end='')
        return
    run(2,'rustc','--edition=2024',*flags,ROOT/'oracle/harvest.rs','-o','harvest')
    data=''.join(sorted(set(run(2,'./harvest').splitlines(keepends=True))))
    vectors=ROOT/'oracle/vectors.tsv'
    if MODE==['record']:
        vectors.write_text(data)
    if vectors.read_text()!=data:
        raise ValueError('Rust answers differ from committed vectors')
    data+=Path("oracle/scope.tsv").read_text()
    tests=replay(data)
    (WORK/'suite.lsrk').write_text(base+tests)
    run(1,LASER,'verify','suite.lsrk','--lean')
    run(2,LASER,'test','suite.lsrk',vectors=len(data.splitlines()))
    run(1,LASER,'build','suite.lsrk','--target=wasm32','--release','--lean','-o','suite.wasm')
    run(2,'node',ROOT/'oracle/wasm.js','suite.wasm')
    for old,new in [('id==204 or','id==203 or'), ('node_type!=5','node_type==5'), ('b" on plan node "','b" on node "')]:
        assert base.count(old)==1
        (WORK/'seed.lsrk').write_text(base.replace(old,new)+tests)
        run(2,LASER,'test','seed.lsrk',refusal=True,mutation=[old,new])


if __name__=='__main__':
    os.environ['DISPLAY_ABI']=str(WORK/'abi')
    try:
        main()
    except Exception as err:
        E['failure']=str(err)
        print('Kept artifacts in',WORK)
        raise
    else:
        shutil.rmtree(WORK)
    finally:
        if MODE!=['bench']:
            Path('evidence.json').write_text(json.dumps(E,indent=2)+'\n')
