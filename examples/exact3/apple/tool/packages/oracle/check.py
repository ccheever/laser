import hashlib, ast, json, os, platform, random, re, statistics, subprocess, sys
from pathlib import Path
from reference import extract

work = Path(os.environ["TMPDIR"]).resolve()
laser = os.environ["LASER"]
mode = sys.argv[1:]
if mode not in ([],["verify"],["replay"],["fast"],["bench"]):
    raise SystemExit("usage: ./check.sh [verify|replay|bench|extended CASE]")
native = os.environ.copy()
if "AT_SDKROOT" in native:
    native["SDKROOT"] = native["AT_SDKROOT"]
evidence = {"host": platform.platform(), "rust_pin":os.environ["EXACT3_PIN"], "commands":[]}

def run(args, refused=False):
    command = " ".join(str(x) for x in args).replace(laser,"laser").replace(str(Path.cwd()),".")
    testing = args[:2]==[laser,'test']
    for attempt in range(2):
        result = subprocess.run(args, cwd=work, text=True, capture_output=True,
                                env=native if args[0]==laser else None,
                                timeout=7500 if testing else 1800)
        log = result.stdout+result.stderr
        evidence["commands"].append([command,result.returncode])
        if not testing: break
        try:
            report=json.loads(result.stdout)
        except ValueError:
            raise SystemExit(log[-1800:])
        assert report["test_report_version"]==2
        assert [e['path'] for e in report['entries']]==[args[2]]
        entry=report["entries"][0]
        if entry['status']=='invalidated' and attempt==0:
            print("Invalidated, retrying",command,entry.get('error'),flush=True)
            continue
        assert entry['status']=='complete' and not report['entry_errors'],entry['error']
        names=re.findall(r'(?m)^pub fn (test_\w+)\(', (work/args[2]).read_text())
        assert sorted(t['name'] for t in entry['tests'])==sorted(names)
        assert all(t['status'] in ('passed','failed') for t in entry['tests'])
        failures=[t['name'] for t in entry['tests'] if t['status']=='failed']
        if refused:
            assert result.returncode==1 and not report['ok'] and report['failed']==len(failures)
            assert any(x.startswith("test_at_") for x in failures),command
            evidence.setdefault("fault_tests",[]).append(failures)
        else:
            assert report['ok'] and not failures and not report['failed'],failures
        log=result.stdout
        break
    if (result.returncode != 0) != refused:
        print(command,log[-2500:])
        raise SystemExit(1)
    return log

def literal(raw):
    return 'b"'+''.join(f'\\x{c:02x}' for c in raw)+'"'

def test(i,name,data,want):
    import decisions
    if name=="interfaces":
        from interfaces import test_stage
        return test_stage(i,data,want,literal)
    if name=="embed":
        boundary=5+int.from_bytes(data[1:5],"little")
        return f"pub fn test_at_{i}() -> bool:\n\tfacets fuel\n\treturn at_packages_embed(ids: {literal(data[5:boundary])}, required: {literal(data[boundary:])})=={want[0]}\n"
    if name=="directory":
        from directory import directory_test
        return directory_test(i,data,want,literal)
    decision=decisions.replay(i,name,data,want,literal)
    if decision: return decision
    if name=="host":
        name="host_object"
    call = f"at_packages_{name}({'flags' if name=='pump' else 'kind'}: {data[0]}, edit dst: buf.as_mut_slice()"
    if name not in ('pump','fragment'):
        mode='' if name=='url_schemes' else f'mode: {data[0]}, '
        call=f"at_packages_{name}({mode}s: {literal(data[1:])}, edit dst: buf.as_mut_slice()"
    if name=="host_object": call=call.replace("at_packages_host_object","at_host_object")
    if name=="sdk_directory":
        split=5+int.from_bytes(data[1:5],"little")
        call=f'at_packages_sdk_directory(dir: {literal(data[5:split])}, name: {literal(data[split:])}, edit dst: buf.as_mut_slice()'
    if name=="resolve" and data[0]==1: call=call.replace("at_packages_resolve(mode: 1, ","at_macos(")
    if name=="sign":
        call=f'at_sign_frameworks(path: {literal(data[1:])}, identity: b"-", hardened: {str(bool(data[0])).lower()}, edit dst: buf.as_mut_slice()'
    n=len(want)
    body=f"""pub fn test_at_{i}() -> bool:
	facets fuel
	var buf: FixedArray[u8,{n+1}]=fixed_new()
	buf[0]=251
"""
    if name in ("adapter","views"):
        direct="at_packages_view_rows" if name=="views" else "at_packages_call_rows"
        body+=f"""	let s={literal(data[1:])}
	let shapes=ms_at(s:, p: 5, i: 6)
	let module=ms_at(s:, p: 0, i: 2)
	let stem=ms_at(s:, p: 0, i: 3)
	var used: u32=0
	var tmp: FixedArray[u8,{n+128}]=fixed_new()
	if not {direct}(s:, module:, stem:, shapes:, edit dst: tmp.as_mut_slice(), edit n: used): return false
	if used!={n}: return false
"""
        if name=="views" and b"emitChanged(_ result:" in want:
            cap=want.index(b"LocalFirst_TapView)") if b"LocalFirst_TapView)" in want else want.index(b"LocalOther_TapView)")
            for stop in (cap+13,want.index(b") }\n",want.index(b"emitChanged(_ result:")),want.index(b"    case \"")):
                body+=f"""	used=0
	if not_unused(s:, module:, stem:, shapes:, edit dst: tmp.as_mut_slice().take_mut({stop}), edit n: used): return false
""".replace("not_unused",direct)
            body+="""
	let list=ms_at(s:, p: ms_at(s:, p: 5, i: 13)+5, i: 2)
	used=0
	if at_packages_props(s:, list:, style: 0, edit dst: tmp.as_mut_slice().take_mut(12), edit n: used): return false
	used=0
"""+("	if not at_packages_props(s:, list:, style: 0, edit dst: tmp.as_mut_slice().take_mut(13), edit n: used) or used!=13: return false\n" if b"    let f: A\n" in want else "	if at_packages_props(s:, list:, style: 0, edit dst: tmp.as_mut_slice().take_mut(13), edit n: used): return false\n")+"""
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
    base=Path('../../../base/snapshot')
    apple=sys.platform=='darwin'
    if not apple and not mode:
        evidence['not_run']=['original macOS and iOS Cargo harvest, linked Apple tool and exact-macos tests, fixture plans and ABI runtime audit require Xcode']
    if mode not in (['replay'],['fast']):
        latest=max(x for x in base.iterdir() if x.is_dir() and x.name.isdigit())
        snapshots={}
        for f in sorted(Path("vendor/base").rglob("*.lsrk")):
            assert f.read_bytes()==(latest/f.name).read_bytes(),f
            snapshots[str(f)]=latest.name
        print('Base snapshot',snapshots,flush=True)
        evidence['base']=snapshots
    import graph
    source=graph.standalone()
    (work/'packages.lsrk').write_text(source)
    evidence["compiler_pin"]=os.environ["K_PIN"]
    evidence["compiler_sha256"]=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    evidence["source_sha256"]=hashlib.sha256(source.encode()).hexdigest()
    vectors=Path("oracle/vectors.tsv").read_bytes()+Path("oracle/images.tsv").read_bytes()+Path("oracle/stage.tsv").read_bytes()+Path("oracle/driver.tsv").read_bytes()+Path("oracle/paths.tsv").read_bytes()
    vectors+=Path("oracle/ownership.tsv").read_bytes()
    evidence["vectors_sha256"]=hashlib.sha256(vectors).hexdigest()
    evidence['compiler']=run([laser,'--version']).strip()
    evidence['rustc']=run(['rustc','--version']).strip()
    if mode not in (['replay'],['fast']):
        log=run([laser,'build','packages.lsrk','--release','--lean','--static-lib','libpackages.a','--emit-abi','abi'])
        a,t=map(int,re.search(r'(\d+)/(\d+) CheckIr',log).groups())
        evidence['lean']=dict(approved=a,residual=t-a)
        print(evidence['lean'],flush=True)
        extract(work)
        if mode==['bench']: return bench()
        run(['rustc','--edition=2021','-O','reference.rs'])
        assert Path('oracle/vectors.tsv').read_text().startswith(run(['./reference']))
        from ownership import generate
        generate(work)
        run(['rustc','--edition=2021','-O','ownership.rs','-L','.','-lstatic=packages'])
        assert Path("oracle/ownership.tsv").read_text()==run(['./ownership'])
        generated=run(['./ownership','compare'])
        print(generated,flush=True)
        evidence['generated']={k:int(n) for k,n in (line.split() for line in generated.splitlines())}
        assert all(v>=1000000 for v in evidence['generated'].values()) and evidence['generated']
        import scale
        evidence["scale"]=scale.measure(work,run)
        from interfaces import extract_driver, extract_stage
        extract_driver(work)
        run(['rustc','--edition=2021','-O','driver.rs'])
        assert Path('oracle/driver.tsv').read_text()==run(['./driver'])
        from interfaces import extract_paths
        extract_paths(work)
        run(['rustc','--edition=2021','-O','paths.rs'])
        assert Path('oracle/paths.tsv').read_text()==run(['./paths'])
        extract_stage(work)
        run(['rustc','--edition=2021','-O','stage.rs'])
        assert Path('oracle/stage.tsv').read_text()==run(['./stage'])
        from images import extract_images
        extract_images(work)
        run(['rustc','--edition=2021','-O','images.rs'])
        assert Path('oracle/images.tsv').read_text()==run(['./images'])
        if not mode and apple:
            import integration
            evidence['oracle']=integration.collect()
            assert (work/'vectors.tsv').read_bytes()==Path('oracle/vectors.tsv').read_bytes()
    tests=[]
    names=[]
    for i,line in enumerate(vectors.decode().splitlines()):
        name,data,want=line.split('\t')
        names.append(name)
        tests.append(test(i,name,bytes.fromhex(data),bytes.fromhex(want)))
    tests.append('pub fn test_at_unknown() -> bool:\n\tvar b: FixedArray[u8,16]=fixed_new()\n\treturn at_packages_fragment(kind: 5, edit dst: b.as_mut_slice())==0\n')
    tests.append(Path('oracle/refusals.lsrk').read_text())
    tests.append(Path("oracle/loans.lsrk").read_text())
    names+=["private"]*3
    tests.append(Path("oracle/provider_bounds.lsrk").read_text())
    names.append("private")
    tests.append(Path("oracle/native_bounds.lsrk").read_text())
    names.append("private")
    tests.append(Path("oracle/image_bounds.lsrk").read_text())
    names.append("private")
    tests.append(Path("oracle/command_bounds.lsrk").read_text())
    names.append("private")
    tests.append(Path("oracle/sdk_bounds.lsrk").read_text())
    names.append("private")
    tests.append(Path("oracle/live_bounds.lsrk").read_text())
    names.append("private")
    tests.append(Path("oracle/requested_bounds.lsrk").read_text())
    names.append("private")
    tests.append(Path("oracle/job_bounds.lsrk").read_text())
    names.append("private")
    evidence["vectors"]={n:names.count(n) for n in sorted(set(names)) if n!="private"}
    import samples
    if mode==['fast']: return samples.fast(source,tests,names,work,laser,run)
    if not mode:
        sweep_inputs=samples.hashes()
    replay=chr(10).join(tests)
    (work/'test.lsrk').write_text(source+'\n'+replay)
    log=run([laser,'test','test.lsrk','--json','--native-timeout-ms','3600000'])
    print(log[:400],flush=True)
    evidence['replay']=json.loads(log)
    assert evidence["replay"]["ok"] and evidence["replay"]["passed"]==replay.count("pub fn test_")
    if mode==['replay']: return
    (work/'wasm.lsrk').write_text(source+'\n'+replay.replace('pub fn test_','@export_abi\npub fn test_'))
    log=run([laser,'build','wasm.lsrk','--target=wasm32','--release','--lean','-o','packages.wasm'])
    a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    print(run(['node',Path('oracle/wasm.js').resolve(),'packages.wasm',str(replay.count('pub fn test_'))]))
    evidence['wasm']=dict(approved=a,residual=t-a,passed=replay.count('pub fn test_'))
    serial=os.environ.get('AT_PACKAGE_SERIAL')=='1'
    if not mode:
        import linked
        evidence['linked']=linked.build(work,laser,run)
        print('Linked',evidence['linked']['approved'],'approved',flush=True)
        if apple and not serial:
            from concurrent.futures import ThreadPoolExecutor
            pool=ThreadPoolExecutor(max_workers=1)
            future=pool.submit(integration.integrated)
    from faults import faults
    evidence["refused"]=[]
    for name,old,new,kind in faults:
        assert old in source,name
        subset="\n".join(t for t,k in zip(tests,names) if k==kind)
        assert subset,name
        import hand
        mutant=source.replace(old,new,1)
        if not hand.fast(work,laser,run,evidence,mutant,subset):
            (work/'bad.lsrk').write_text(mutant+'\n'+subset)
            run([laser,'test','bad.lsrk','--json','--native-timeout-ms','3600000'],True)
        evidence['refused'].append(name)
        print("refused",name,flush=True)
    if not mode and apple:
        if serial:
            evidence['integration']=integration.integrated()
        else:
            evidence['integration']=future.result()
            pool.shutdown()
    if not mode:
        # Samples may finish concurrently. Bind them to the same inputs on
        # both sides of the differential, before publishing any evidence.
        assert sweep_inputs==samples.hashes()
        evidence['mutation_samples']=samples.verify()
    assert hashlib.sha256(Path(laser).read_bytes()).hexdigest()==evidence["compiler_sha256"]
    Path("evidence.json" if not mode else work/"differential.json").write_text(json.dumps(evidence,indent=2)+'\n')

    if any(x['exit'] for x in evidence.get('integration',[])): raise SystemExit(1)
    if not mode and apple:
        import tracking, fixture_plans
        evidence["fixture_plans"]=fixture_plans.verify(integration)
        evidence['adapter']=tracking.verify(integration)
        Path("evidence.json").write_text(json.dumps(evidence,indent=2)+'\n')

main()
