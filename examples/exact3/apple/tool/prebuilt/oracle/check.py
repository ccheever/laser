import vectors
import hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
env = os.environ
w = Path(env["TMPDIR"]).resolve()
laser = env["LASER"]
kenv = dict(env)
sdk = env.get("AT_SDKROOT")
if not sdk and platform.system() == "Darwin":
    sdk = next((str(p) for p in Path("/Library/Developer/CommandLineTools/SDKs").glob("MacOSX26*.sdk")), None)
if sdk:
    kenv["SDKROOT"] = sdk

def run(*args, cwd=w, **kw):
    return subprocess.check_output(args, cwd=cwd, text=True, env=kenv if args[0] == laser else env, **kw)

def lit(b):
    return 'b"' + ''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in b)+'"'

def origin():
    rust = Path(env["RUST_TREE"]).resolve()
    source = (rust/"apple/tool/src/build/dev_host.rs").read_text()
    start = source.index("fn validate_commit(")
    (w/"validate.rs").write_text(source[start:source.index("\n}",start)+2])
    shutil.copy("oracle/harvest.rs",w)
    run("rustc","--edition=2021","harvest.rs","-o","harvest")
    raw = run("./harvest")
    assert raw == vectors.read('commit.tsv'), "Rust commit vectors changed"
    return len(raw.splitlines())

def probes():
    body = ''
    for i,line in enumerate(vectors.read('commit.tsv').splitlines()):
        raw,ok,error=line.split('\t')
        assert bool(ok)!=bool(error)
        value = lit(bytes.fromhex(raw))
        body+=f"""
pub fn test_commit_{i}() -> bool:
	facets no_gc, fuel
	var buf: FixedArray[u8, 41]=fixed_new()
	buf[0]=7
	buf[40]=8
	let short=at_prebuilt_commit(commit: {value}, edit dst: buf.as_mut_slice().take_mut(39))
	if short!={-40 if ok else 0} or buf[0]!=7: return false
	let n=at_prebuilt_commit(commit: {value}, edit dst: buf.as_mut_slice().take_mut(40))
	if n!={len(ok)} or buf[40]!=8: return false
	return {f'buf.as_slice().eq_at(0, b"{ok}")' if ok else 'buf[0]==7'}
"""
    from replay import cases, leases, jobs, stamp
    import sdk, pack, hooks
    return body+cases(lit)+leases(lit)+jobs(lit)+stamp(lit)+sdk.cases(lit)+pack.cases(lit)+pack.words(lit)+pack.ledgers(lit)+hooks.cases(lit)

def join():
    import join as source
    return source.join(w)

def build():
    body=join()
    (w/"prebuilt.lsrk").write_text(body)
    opts=["build","prebuilt.lsrk","--release","--lean","--static-lib","libprebuilt.a","--emit-abi","abi"]
    log=run(laser,*opts)
    print(log,flush=True)
    a,t=map(int,re.search(r'(?:LEAN |(?=\d+/\d+ CheckIr))(\d+)/(\d+)',log).groups())
    return dict(command="laser "+" ".join(opts),approved=a,residual=t-a,sha256=hashlib.sha256(body.encode()).hexdigest())

def replay():
    import fixed
    body=join()+probes()+''.join(fixed.replay(name) for name in ('metadata','environment','holder','diagnostic'))
    (w/"test.lsrk").write_text(body)
    cmd=["test","test.lsrk","--json","--pilot-fuel","200000000","--native-timeout-ms","3600000"]
    data=json.loads(run(laser,*cmd))
    count=body.count('\npub fn test_')
    assert data['ok'] and data['passed']==count and len(data['entries'])==1 and data['entries'][0]['status']=='complete',data
    print(count,"native replays")
    portable=body.replace('\npub fn test_', '\n@export_abi\npub fn test_')
    (w/"portable.lsrk").write_text(portable)
    compile=["build","portable.lsrk","--release","--lean","--target=wasm32","--wasm-ld-arg=-zstack-size=2097152","-o","test.wasm"]
    log=run(laser,*compile)
    print(log)
    approved,total=map(int,re.search(r'(?:LEAN |(?=\d+/\d+ CheckIr))(\d+)/(\d+)',log).groups())
    assert int(run("node",root/"oracle/wasm.js","test.wasm",str(count)))==count
    return dict(command="laser "+" ".join(cmd),passed=count,arms=data['arms'],wasm=count,wasm_approved=approved,wasm_residual=total-approved,wasm_command="laser "+" ".join(compile)+" && node oracle/wasm.js test.wasm "+str(count))

def differential(result,raw):
    import hooks, pack
    import sdk as sdk_probe
    assert raw==vectors.read('rows.tsv').encode(), "Rust resident vectors changed"
    result["oracle"].update(resident=len(raw.splitlines()),resident_command="cargo test --offline --locked -p exact-apple-tool --lib harvest_prebuilt_cases -- --test-threads=1")
    for mod,file in [(hooks,'hooks.tsv'),(pack,'pack.jsons'),(sdk_probe,'sdk.tsv')]:
        observed=mod.read(w) if mod is sdk_probe else mod.harvest(w)
        assert observed==Path('oracle',file).read_text(),file
    assert pack.ledger(w)==Path('oracle/ledger.tsv').read_text()
    result['pack_traces']=dict(command="rustc --edition=2021 pack_trace.rs with Cargo dependencies and libprebuilt.a",passed=pack.trace(w))
    def lines(file): return len(Path('oracle',file).read_text().splitlines())
    rest=Path('oracle/pack.jsons').read_text().strip()
    manifests=0
    while rest:
        _,end=json.JSONDecoder().raw_decode(rest)
        rest=rest[end:].strip()
        manifests+=1
    result['oracle'].update(ledgers=lines('ledger.tsv'),sdk=lines('sdk.tsv'),hooks=lines('hooks.tsv'),manifests=manifests,
        additional=['rustc --edition=2021 hooks.rs','rustc --edition=2021 sdk.rs','rustc --edition=2021 pack.rs with Cargo dependencies','rustc --edition=2021 ledger.rs with Cargo dependencies'])
    result["differential"]=replay()

def main():
    import pins
    base=pins.snapshots()
    if sys.argv[1:]==["build"]:
        build()
        return
    if sys.argv[1:]==["replay"]:
        replay()
        return
    pin=run(laser,"--version").strip()
    result=dict(compiler=pin,compiler_pin=re.search("git=([a-f0-9]+)",pin)[1],rust_pin=env["EXACT3_PIN"],rustc=run("rustc","--version").strip(),host=platform.platform())
    result["oracle"]=dict(command="rustc --edition=2021 harvest.rs -o harvest && ./harvest",commit=origin())
    result["rung1"]=build()
    if sys.argv[1:]==["bench"]:
        shutil.copy("oracle/bench.rs",w)
        run("rustc","--edition=2021","-O","-Awarnings","bench.rs","-L.","-lstatic=prebuilt","-o","bench")
        rows=[json.loads(row) for row in run("./bench").splitlines()]
        print(rows)
        Path("bench.json").write_text(json.dumps(dict(workload="commit-40",batch=100000,
            columns_ns=["rust","k","shipping","rust_control"],pairs=rows,output_bytes=40,
            heap_payload_bytes=[0,0,40,0],compiler=pin,rustc=result["rustc"]),indent=2)+"\n")
        return
    import workspace, integration, integration_run, record, generate, plan_cases, controls
    result['base']=base
    result['escape_table']=pins.unicode_table()
    if 'K_PIN' in env:
        assert result['compiler_pin']==env['K_PIN']
    Path('evidence.json').unlink(missing_ok=True)
    workspace.reset()
    result['stock']=integration.suite(w,'exact-apple-tool',['--lib','build::prebuilt::','--','--test-threads=1'],'stock')
    result['stock_ratchet']=integration.suite(w,'exact-apple-tool',['--lib','--','--exact',
        'ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result'],'stock-ratchet')
    result['stock_tool']=integration.suite(w,'exact-apple-tool',integration_run.tool_args,'stock-tool')
    raw=workspace.harvest(w)
    differential(result,raw)
    subprocess.run([sys.executable,'-B','oracle/combined_check.py'],env=kenv,check=True)
    import combined_check
    result['joined']=record.joined(json.loads((w/'combined.json').read_text()),combined_check.run_vectors(w))
    result['joined_wasm']=combined_check.wasm_vectors(w,result['joined']['wire_checks'])
    result['mutations']=record.mutations(w)
    result['mutations']['inputs_sha256']=pins.verify(w,result['compiler_pin'])
    result['generated']=generate.generate(1000000,'all')
    for name in ['metadata','environment','holder','diagnostic']:
        assert (w/(name+'.jsonl')).read_bytes()==Path('oracle',name+'.jsonl').read_bytes(),name
    result['generated_stages']=generate.stages(1000000)
    result['generated_plan']=plan_cases.run(1000000)
    integration.install()
    result['controls']=controls.check(w)
    result['focused']=integration.focused(w)
    result['integration']=integration_run.run(w)
    if platform.system()=='Darwin' and result['focused']['exit']==0:
        import ignored
        result['integration']['sdk']=ignored.sdk(w,workspace.tree)
        result['integration']['rebuild']=ignored.sdk(w,workspace.tree,rebuild=True)
        if result['integration']['resident']['exit']==0:
            for target in ['resident_sources','resident']:
                result['integration']['specimen_'+target]=ignored.specimen(w,workspace.tree,target)
    assert run(laser,"--version").strip()==pin
    result['same_failures']=integration.compare(result['stock_tool'],result['integration']['tool'])
    record.save(result)
    suites=[result['stock'],result['focused']]+[v for k,v in result['integration'].items() if k!='tool']
    if (not result['same_failures'] or not result['stock_ratchet']['complete']
        or not set(result['stock_ratchet']['failure_names'])<=set(result['stock_tool']['failure_names'])
        or any(r['exit'] or not r.get('complete',True) for r in suites) or result['mutations']['unexplained']):
        raise SystemExit(1)

if __name__=="__main__":
    main()
