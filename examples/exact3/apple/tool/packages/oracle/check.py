import ast, json, os, platform, random, re, statistics, subprocess, sys
from pathlib import Path
from reference import extract

work = Path(os.environ["TMPDIR"]).resolve()
laser = os.environ["LASER"]
mode = sys.argv[1:]
native = os.environ.copy()
if "AT_SDKROOT" in native:
    native["SDKROOT"] = native["AT_SDKROOT"]
evidence = {"host": platform.platform(), "rust_pin":os.environ["EXACT3_PIN"], "commands":[]}

def run(args, refused=False):
    command = " ".join(str(x) for x in args).replace(laser,"laser").replace(str(Path.cwd()),".")
    result = subprocess.run(args, cwd=work, text=True, capture_output=True,
                            env=native if args[0]==laser else None,timeout=120)
    log = result.stdout+result.stderr
    evidence["commands"].append([command,result.returncode])
    if (result.returncode != 0) != refused or (refused and "FAIL test_at_" not in log):
        print(command,log[-2500:])
        raise SystemExit(1)
    return log

def literal(raw):
    return 'b"'+''.join(f'\\x{c:02x}' for c in raw)+'"'

def test(i,name,data,want):
    import decisions
    if name=="directory":
        from directory import directory_test
        return directory_test(i,data,want,literal)
    decision=decisions.replay(i,name,data,want,literal)
    if decision: return decision
    call = f"at_packages_{name}({'flags' if name=='pump' else 'kind'}: {data[0]}, edit dst: buf.as_mut_slice()"
    if name not in ('pump','fragment'):
        mode='' if name=='url_schemes' else f'mode: {data[0]}, '
        call=f"at_packages_{name}({mode}s: {literal(data[1:])}, edit dst: buf.as_mut_slice()"
    n=len(want)
    body=f"""pub fn test_at_{i}() -> bool:
	facets fuel
	var buf: FixedArray[u8,{n+1}]=fixed_new()
	buf[0]=251
"""
    if n:
        body+=f"""	if {call}.take_mut({n-1}))!=-{n} or buf[0]!=251: return false
"""
    return body+f"""	buf[{n}]=253
	let count={call}.take_mut({n}))
	return count=={n} and buf[{n}]==253 and buf.as_slice().eq_at(0,{literal(want)})
"""

def bench():
    import statistics as st
    prefix=(work/'reference.rs').read_text().split('fn main()')[0]
    (work/'bench.rs').write_text(prefix+Path('oracle/bench.rs').read_text())
    run(['rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=packages'])
    rows=[ast.literal_eval(line) for line in run(['./bench']).splitlines()]
    rng=random.Random(1024)
    ratios={}
    for i,name in [(1,'reserved'),(2,'shipping'),(3,'repeat_vs_reserved')]:
        r=[row[3 if i==3 else 0][0]/row[1 if i==3 else i][0] for row in rows]
        res=sorted(st.median(rng.choices(r,k=len(r))) for _ in range(4000))
        ratios[name]=[res[99],st.median(r),res[3900]]
    print(rows,ratios)
    Path("baseline.json").write_text(json.dumps(dict(columns=['K','Rust reserved','Rust shipping','Rust repeat'],units=['ns','bytes emitted','peak capacity'],samples=rows,ratios=ratios,compiler=evidence['compiler'],rustc=evidence['rustc']),indent=2)+'\n')

def main():
    source="\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())
    source=re.sub(r"^from .*$","",source,flags=re.M)
    (work/'packages.lsrk').write_text(source)
    evidence['compiler']=run([laser,'--version']).strip()
    evidence['rustc']=run(['rustc','--version']).strip()
    if mode!=['replay']:
        log=run([laser,'build','packages.lsrk','--release','--lean','--static-lib','libpackages.a','--emit-abi','abi'])
        a,t=map(int,re.search(r'(\d+)/(\d+) CheckIr',log).groups())
        evidence['lean']=dict(approved=a,residual=t-a)
        print(evidence['lean'],flush=True)
        extract(work)
        if mode==['bench']: return bench()
        run(['rustc','--edition=2021','-O','reference.rs'])
        assert Path('oracle/vectors.tsv').read_text().startswith(run(['./reference']))
        if not mode:
            import integration
            evidence['oracle']=integration.collect()
            assert (work/'vectors.tsv').read_bytes()==Path('oracle/vectors.tsv').read_bytes()
    tests=[]
    for i,line in enumerate(Path('oracle/vectors.tsv').read_text().splitlines()):
        name,data,want=line.split('\t')
        tests.append(test(i,name,bytes.fromhex(data),bytes.fromhex(want)))
    tests.append('pub fn test_at_unknown() -> bool:\n\tvar b: FixedArray[u8,16]=fixed_new()\n\treturn at_packages_fragment(kind: 5, edit dst: b.as_mut_slice())==0\n')
    tests.append(Path('oracle/refusals.lsrk').read_text())
    replay='\n'.join(tests)
    (work/'test.lsrk').write_text(source+'\n'+replay)
    log=run([laser,'test','test.lsrk','--json'])
    print(log[:400],flush=True)
    evidence['replay']=json.loads(log)
    if mode==['replay']: return
    (work/'wasm.lsrk').write_text(source+'\n'+replay.replace('pub fn test_','@export_abi\npub fn test_'))
    log=run([laser,'build','wasm.lsrk','--target=wasm32','--release','--lean','-o','packages.wasm'])
    a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    print(run(['node',Path('oracle/wasm.js').resolve(),'packages.wasm',str(len(tests))]))
    evidence['wasm']=dict(approved=a,residual=t-a,passed=len(tests))
    seeds={'routes':('if mode>=2 and split==4','if mode>=3 and split==4'),'registry':('appModuleCommand','appModuleCommandX'),'schemes':('if p<split: p=ms_end','if false: p=ms_end'),'fragment':('nativeViewType','nativeViewTypo'),'pump':('modules and js','modules or js')}
    for name,(old,new) in seeds.items():
        assert old in source
        (work/'bad.lsrk').write_text(source.replace(old,new,1)+'\n'+replay)
        run([laser,'test','bad.lsrk'],True)
    evidence['refused']=list(seeds)
    if not mode: evidence['integration']=integration.integrated()
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

    if any(x['exit'] for x in evidence.get('integration',[])): raise SystemExit(1)

main()
