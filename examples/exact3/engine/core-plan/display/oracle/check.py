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
sources = ["vendor/base/text.lsrk"] + [line for line in Path("join.txt").read_text().splitlines()
                                    if line and not line.startswith('#')]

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
    if args[0]=="./audit" and args[1]=="grammar" and not p.returncode:
        counts=re.search(r"exemptions (\d+) offsets (\d+)", s)
        entry.update(viewport_exemptions=int(counts[1]),offsets_covered=int(counts[2]))
    if refusal:
        entry["refused"] = bool(p.returncode and m and int(m[1])<int(m[2]))
        packet=re.search(r"packet (\d+) rejected \(status (\d+)\)", s)
        if packet:
            entry.update(rejected_packet=int(packet[1]),status=int(packet[2]))
    if (not entry['refused'] if refusal else p.returncode!=0):
        if args[:2] == ["./audit","reply"] and p.returncode == 0:
            raise RuntimeError(f"{desc}: adapter result unchanged after altering K reply")
        print(s[-3000:])
        raise RuntimeError(desc)
    if rung==1 and args[2]=="display.lsrk" and entry.get("lean_approved",-1)<719:
        raise RuntimeError("Display Lean approval count below the reviewed floor of 719")
    if m or 'lean_approved' in entry:
        print(entry,flush=True)
    return s


def pin(k):
    keys = ['K_PIN','LASER_PIN','COMPILER_PIN'] if k=='compiler' else ['EXACT3_PIN']
    for key in keys:
        if os.environ.get(key):
            return os.environ[key]
    if 'KPORT' in os.environ:
        path = Path(os.environ['KPORT'])/(k+'-pin')
        if path.exists():
            return run(0,'cat',path).strip()
    return run(0,'git','rev-parse','HEAD',cwd=RUST if k=='exact3' else LASER.parents[2]).strip()


def rust():
    log = run(2,"cargo","build","--offline","--locked","--release","-p","exact-core-plan",
              "--message-format=json",cwd=RUST)
    paths = {}
    out = None
    deps=set()
    for line in log.splitlines():
        if line.startswith('{'):
            obj=json.loads(line)
            if obj.get('reason')=='build-script-executed' and 'exact-core-plan' in obj['package_id']:
                out = obj['out_dir']
            if obj.get('reason')!='compiler-artifact': continue
            for path in obj.get("filenames",[]):
                if path.endswith((".rlib",".so",".dylib")):
                    deps.add(Path(path).parent)
                    name = obj["target"]["name"]
                    if name not in paths or obj["profile"]["opt_level"]!="0":
                        paths[name]=Path(path)
    (WORK/'deps').write_text('\n'.join('-Ldependency='+str(d) for d in sorted(deps)))
    if MODE!=['bench']:
        import adapter_probe
        entries = adapter_probe.build(run,RUST,WORK,paths,out)
        for mode in ("edges","mixed","shared","caption","unread","scope","depth"):
            run(2,"./audit",mode)
        run(2,"./audit","grammar",seed="0x1258",operations=[23,35,36,39,59,43,51,46,56])
        for name in entries:
            run(2,"./audit","entry",name)
            run(2,"./audit","skip",name,refusal=True,mutation="skip-"+name)
            run(2,"./audit","reply",name,refusal=True,mutation="change-reply-"+name)
    return ['-Clto=thin','-Cpanic=abort','@deps',
            *[f'--extern={k}={paths[k]}' for k in ['exact_core_plan','exact_plan']]]


def join():
    from collections import Counter
    source='\n'.join(f.read_text() for f in [Path(os.environ.get('DISPLAY_TYPES',ROOT.parent/'types.lsrk')), *map(Path,sources)])
    names=Counter(re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',source,re.M))
    duplicates=[name for name,count in names.items() if count>1]
    if duplicates: raise ValueError('duplicate K declarations '+str(duplicates))
    return source


def replay(data):
    tests=Path("replay.lsrk").read_text()
    from private import cases
    from struct import pack
    def le(*words):
        return pack('<'+'I'*len(words),*map(int,words))
    ids = b""
    packets=[]
    for op,a,t,res,w,b in cases():
        packets.append(le(op,len(a),len(t),res,len(w),len(b))+le(*a)+t+le(*w)+b)
    for line in data.splitlines():
        if line.startswith("carried"):
            _,ident,value=line.split()
            ids+=le(ident)+bytes([int(value)])
            continue
        op,a,t,res,w,b=line.split("\t")
        a,w=[le(*(s.split(",") if s else [])) for s in (a,w)]
        t,b=bytes.fromhex(t),bytes.fromhex(b)
        packets.append(le(op,len(a)//4,len(t),res,len(w)//4,len(b))+a+t+w+b)
    batch=b""
    count=0
    for packet in packets+[None]:
        if batch and (not packet or len(batch)+len(packet)>2048 or count==16):
            payload="".join(f"\\x{x:02x}" for x in batch)
            tests+=f'\npub fn test_cp_display_{len(tests)}() -> bool:\n\tfacets fuel\n\treturn cp_display_batch(b"{payload}")\n'
            batch=b""
            count=0
        if packet:
            batch+=le(len(packet))+packet
            count+=1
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


def generated(flags):
    rustc = ["rustc", "--edition=2024", "-O", *flags, "-Lnative=abi", "-lstatic=display"]
    run(2, *rustc, ROOT/"oracle/generated.rs", "-o", "generated")
    run(2, "./generated", seed="0x1709", comparison="promotion rows, need, diagnostic and UTF-8 errors")
    # Each probe must distinguish a real adapter call from a skipped one.
    shutil.copyfile(ROOT/"oracle/generated.rs", WORK/"generated.rs")
    shutil.copytree(ROOT/"oracle/adapter", WORK/"adapter")
    probes = [
        ("tier2.rs", "carried", "ffi::cp_tier2_carried_style(id).unwrap()", "false"),
        ("display_bridge.rs", "query", "ffi::cp_display_query(op, &self.a, &self.text, work, dst).unwrap()", "0"),
    ]
    for file, mode, call, value in probes:
        run(2, "./generated", mode)
        path = WORK/"adapter"/file
        text = path.read_text()
        if text.count(call) != 1:
            raise ValueError("Expected a single adapter call to " + call)
        path.write_text(text.replace(call, value))
    run(2, *rustc, "generated.rs", "-o", "skipped")
    for file, mode, call, value in probes:
        run(2, "./skipped", mode, refusal=True, mutation=[call,value])


def mutate():
    import csv
    files=[s for s in sources if not s.startswith("vendor/")]
    from collections import Counter
    # Keep a new report per run. A failed command cannot reuse old rows.
    mutation_dir=WORK/'mutations'
    mutation_dir.mkdir()
    p=subprocess.run(["./oracle/mutate.sh",*files],text=True,stdout=subprocess.PIPE,
                     stderr=subprocess.STDOUT,env=dict(os.environ,CARGO_TARGET_DIR=str(mutation_dir)))
    print(p.stdout,flush=True)
    results=[]
    sizes={}
    for name in files:
        with (mutation_dir/(name+'.tsv')).open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        sizes[name]=len(rows)
        results.extend(rows)
    def key(r):
        return tuple(r[col] for col in ('file','line','was','became','source'))
    with Path("mutation-survivors.tsv").open() as f:
        allowed=list(csv.DictReader(f,delimiter='\t'))
    if any(not row['reason'].strip() for row in allowed):
        raise ValueError('Every equivalent change needs a reason')
    refused=sum(r['result']=='refused' for r in results)
    survivors=[r for r in results if r["result"]=="SURVIVED"]
    explained=Counter(map(key,survivors))==Counter(map(key,allowed))
    E["rungs"]["2"].append(dict(command="./oracle/mutate.sh "+" ".join(files),
                                 exit=p.returncode,mutation="kmutate --seed 1, default maximum 40 per file",
                                 tried=len(results),refused=refused,per_file=sizes,
                                 survivors=survivors,all_survivors_explained=explained))
    if (p.returncode!=int(bool(survivors)) or not explained or
        refused+len(survivors)!=len(results) or
        any(n!=(23 if name=='tier2.lsrk' else 40) for name,n in sizes.items())):
        raise RuntimeError("mutation check incomplete or survivor ledger differs")
    with (ROOT/"mutation-sample.tsv").open('w') as f:
        w=csv.DictWriter(f,fieldnames=list(results[0]),delimiter='\t',lineterminator='\n')
        w.writeheader()
        w.writerows(results)


def main():
    E.update(exact3=pin('exact3'),compiler=pin('compiler'),rustc=run(0,'rustc','--version').strip(),
             compiler_sha256=hashlib.sha256(LASER.read_bytes()).hexdigest())
    if not all(re.fullmatch(r'[a-f0-9]{40}',E[key]) for key in ('compiler','exact3')):
        raise RuntimeError('Expected full Exact3 and compiler pins')
    if MODE!=['build'] and E['rustc'].split()[1] != '1.100.1':
        raise RuntimeError('Wrong toolchain for the pinned Rust reference')
    import snapshot
    E["base"]=snapshot.verify()
    base=join()
    build(base)
    if MODE==['mutate']:
        mutate()
        return
    if MODE==['build']:
        return
    if MODE!=['bench']:
        run(2,"python3","-B",ROOT/"oracle/integration_test.py")
    flags=rust()
    if MODE==['bench']:
        run(0,'rustc','--edition=2024','-O',*flags,'-Lnative=abi','-lstatic=display',
            ROOT/'oracle/bench.rs','-o','bench')
        print(run(0, shutil.which('time'), '-l' if sys.platform=='darwin' else '-v', './bench'),end='')
        return
    run(2,'rustc','--edition=2024','-O','-Lnative=abi','-lstatic=display',
        ROOT/'oracle/whitespace.rs','-o','whitespace')
    run(2,'./whitespace',comparison='char::is_whitespace on every Unicode scalar')
    generated(flags)
    if MODE==['check'] or MODE==['record']:
        import concurrent.futures
        from integration import integrated
        global pool, future
        pool=concurrent.futures.ThreadPoolExecutor(max_workers=1)
        future=pool.submit(integrated,RUST,WORK,MODE==['record'])
    run(2,'rustc','--edition=2024',*flags,ROOT/'oracle/harvest.rs','-o','harvest')
    harvested = run(2,'./harvest') + (WORK/'edges.tsv').read_text()
    data=''.join(sorted(set(harvested.splitlines(keepends=True))))
    (WORK/'vectors.tsv').write_text(data)
    vectors=ROOT/'oracle/vectors.tsv'
    if MODE==['record']:
        vectors.write_text(data)
    if vectors.read_text()!=data:
        raise ValueError('Rust answers differ from committed vectors')
    from private import cases
    E.update(vectors=len(data.splitlines()),private_cases=len(list(cases())))
    if MODE==['record']:
        future.result()
    data+=Path("oracle/scope.tsv").read_text()
    E["vectors"]=len(data.splitlines())
    tests=replay(data)
    (WORK/'suite.lsrk').write_text(base+tests)
    run(1,LASER,'verify','suite.lsrk','--lean')
    run(2,LASER,'test','suite.lsrk',vectors=len(data.splitlines()))
    run(1,LASER,'build','suite.lsrk','--target=wasm32','--release','--lean','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=131072','-o','suite.wasm')
    run(2,'node',ROOT/'oracle/wasm.js','suite.wasm')
    for old,new in [('id==204 or id==67','id==203 or id==67'), ('node_type!=5','node_type==5'), ('b" on plan node "','b" on node "')]:
        if base.count(old)!=1: raise ValueError('seed needs one target: '+old)
        subset=''.join(line+'\n' for line in data.splitlines() if line.startswith(('carried','1\t','2\t','3\t','4\t')))
        (WORK/'seed.lsrk').write_text(base.replace(old,new)+replay(subset))
        run(2,LASER,'test','seed.lsrk',refusal=True,mutation=[old,new])
    from audit_faults import FAULTS
    run(2,"python3","-B","oracle/mutation.py","native",cwd=ROOT)
    run(2,"python3","-B","oracle/mutation.py",cwd=ROOT)
    for name,(old,new) in FAULTS.items():
        run(2,"python3","-B","oracle/mutation.py","native",name,cwd=ROOT,
            refusal=True,mutation=[old,new])
    if future:
        mutate()


if __name__=='__main__':
    if MODE not in (['check'],['record'],['bench'],['quick'],['build'],['mutate']): raise SystemExit('unknown check mode')
    os.environ['DISPLAY_ABI']=str(WORK/'abi')
    future=None
    try:
        try:
            main()
            if hashlib.sha256(LASER.read_bytes()).hexdigest() != E["compiler_sha256"]:
                raise RuntimeError("Compiler changed during check. Rerun with a single pin.")
        finally:
            if future:
                E["rungs"]["3"]=future.result()
                pool.shutdown()
    except Exception as err:
        E['failure']=str(err)
        print('Kept artifacts in',WORK)
        raise
    else:
        if future:
            from integration import verdict
            code,message=verdict(E["rungs"]["3"])
            E["integration"]=dict(exit=code,message=message)
            print(message,flush=True)
            if code:
                E['failure']=message
                raise SystemExit(code)
        if MODE==['build']: print(WORK/'abi')
        else: shutil.rmtree(WORK)
    finally:
        if MODE in (['check'],['record']):
            Path('evidence.json').write_text(json.dumps(E,indent=2)+'\n')
