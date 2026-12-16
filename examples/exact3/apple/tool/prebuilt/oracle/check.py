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
    assert raw == Path("oracle/commit.tsv").read_text(), "Rust commit vectors changed"
    return len(raw.splitlines())

def probes():
    body = ''
    for i,line in enumerate(Path("oracle/commit.tsv").read_text().splitlines()):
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
    import sdk
    return body+cases(lit)+leases(lit)+jobs(lit)+stamp(lit)+sdk.cases(lit)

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
    body=join()+probes()
    (w/"test.lsrk").write_text(body)
    cmd=["test","test.lsrk","--json","--pilot-fuel","200000000"]
    data=json.loads(run(laser,*cmd))
    count=body.count('\npub fn test_')
    assert data['ok'] and data['passed']==count and len(data['entries'])==1 and data['entries'][0]['status']=='complete',data
    print(count,"native replays")
    portable=body.replace('\npub fn test_', '\n@export_abi\npub fn test_')
    (w/"portable.lsrk").write_text(portable)
    compile=["build","portable.lsrk","--release","--lean","--target=wasm32","--wasm-ld-arg=-zstack-size=2097152","-o","test.wasm"]
    print(run(laser,*compile))
    assert int(run("node",root/"oracle/wasm.js","test.wasm",str(count)))==count
    return dict(command="laser "+" ".join(cmd),passed=count,arms=data['arms'],wasm=count,wasm_command="laser "+" ".join(compile)+" && node oracle/wasm.js test.wasm "+str(count))

def main():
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
    import workspace
    raw=workspace.harvest(w)
    assert raw==Path("oracle/rows.tsv").read_bytes(), "Rust resident vectors changed"
    result["oracle"].update(resident=len(raw.splitlines()),resident_command="cargo test --offline --locked -p exact-apple-tool --lib harvest_prebuilt_cases -- --test-threads=1")
    result["differential"]=replay()
    Path("evidence.json").write_text(json.dumps(result,indent=2)+"\n")

if __name__=="__main__":
    main()
