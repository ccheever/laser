"""Independently observe successful K calls per test. The gate uses plain bindings."""
from collections import defaultdict
from pathlib import Path
import hashlib,json,os,re,subprocess
from extended import summary
s=Path(os.environ['S'])
wd=s/'overlay/game'
out=s/'observe'
out.mkdir(exist_ok=True)
# Store once per function and test thread. Only the generated bindings of
# this extra build are instrumented. Do not use it for allocation assertions.
def instrument(m):
    prefix=m[0].replace("{\n","{\n"+"""
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(||std::env::var("PC_SKIP_K").as_deref()==Ok("API")){
        use std::io::Write;
        writeln!(std::fs::OpenOptions::new().append(true).open(std::env::var_os("PC_CALLS").unwrap()).unwrap(),"!API").unwrap();
        return Err(LaserError::ContractViolation);
    }
""".replace("API",m[1]),1)
    return prefix+'''
    std::thread_local! { static SEEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    SEEN.with(|flag| {
        if !flag.replace(true){
            use std::io::Write;
            if let Some(name)=std::thread::current().name(){
                let line=format!("{}\\t'''+m[1]+'''\\n",name);
                std::fs::OpenOptions::new().append(true).open(std::env::var_os("PC_CALLS").unwrap())
                    .unwrap().write_all(line.as_bytes()).unwrap();
            }
        }
    });'''
def run():
    abi=(s/'abi/pc.rs').read_text()
    code,n=re.subn(r'(?ms)^pub fn (pc_\w+)\([^\n]+?\{\n(?:(?!^\}).)*?LaserError::from_status\(st\)\?;',instrument,abi)
    assert n==len(re.findall(r'(?m)^pub fn pc_',abi)) and n
    (out/'tracked.rs').write_text(code)
    lib=out/'libpc_bridge.rlib'
    cmd=['rustc','--edition=2021','--crate-type=rlib','--crate-name=pc_bridge',str(out/'tracked.rs'),
         '-L',str(s),'-lstatic=pc','-o',str(lib)]
    subprocess.run(cmd,cwd=wd,check=True)
    report=dict(compile=cmd,source_sha256=hashlib.sha256((s/'pc.lsrk').read_bytes()).hexdigest(),exports=n)
    env=dict(os.environ,CARGO_TARGET_DIR=str(out/'target'),SWEEP_CASES=','.join(map(str,range(12))))
    env['RUSTFLAGS']=env['RUSTDOCFLAGS']='-Ldependency='+str(out)+' --extern pc_bridge='+str(lib)
    report['SWEEP_CASES']=env['SWEEP_CASES']
    tests=wd/'physics/core/tests/shared'
    selected={}
    for p in [*sorted(tests.glob('*.rs')),wd/'physics/core/src/tier_sweep_paths_tests.rs']:
        if p.stem in ('heap','contact_product','resting_stacks','sweep_families'):continue
        cases=re.findall(r'#\[test\](?:(?!#\[test\]).)*?fn (\w+)\(',p.read_text(),re.S)
        if cases:selected[p.name]=cases
    status=0
    for package in ['core','sources','2d','3d']:
        path=out/(package+'.calls')
        path.write_text('')
        env['PC_CALLS']=str(path)
        args=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-physics-'+package]
        if package in ('2d','3d'):
            args+=['--lib']
            for target in ['authoring','continuation','durable_save','kinematic','play','queries','save_layout','swept_rest']:
                args+=['--test',target]
            args+=['--','--include-ignored','--test-threads=2',*[c for group in selected.values() for c in group]]
        else:args+=['--','--test-threads=2']
        result=subprocess.run(args,cwd=wd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (out/(package+'.log')).write_text(result.stdout)
        seen=defaultdict(set)
        for line in path.read_text().splitlines():
            name,api=line.split('\t')
            seen[name].add(api)
        entry=report[package]=dict(command=args,exit=result.returncode,**summary(result.stdout),
            calls={name:sorted(seen[name]) for name in sorted(seen)})
        print(package,entry['totals'],len(seen),'test threads reached K',flush=True)
        if package in ('2d','3d'):
            names={t.split('::')[-1] for t,state in entry['tests'] if state=='ok' and t in seen}
            entry['observed_files']=[f for f,cases in selected.items() if set(cases)<=names]
        if result.returncode:print(result.stdout[-900:])
        status|=result.returncode or int(not entry['totals'] or not seen)
        Path('oracle/observed.json').write_text(json.dumps(report,indent=2)+'\n')
    if status:return status
    profile=out/'profile'
    args=['rustc','--edition=2021','--test','oracle/profile_check.rs','-Ldependency='+str(out),
          '--extern','pc_bridge='+str(lib),'-o',str(profile)]
    subprocess.run(args,check=True)
    report['profile_compile']=args
    for key in ('profile','entries'):
        path=out/(key+'.calls')
        path.write_text('')
        env['PC_CALLS']=str(path)
        if key=='profile':
            args=[str(profile)]
            result=subprocess.check_output(args,env=env,text=True)
        else:
            args=['cargo','test','--offline','--locked','-p','exact-game-physics-core','--test','pc_entries','--','--test-threads=1']
            for root,ctx in [(s/'stock/game',os.environ),(wd,env)]:
                test=root/'physics/core/tests/pc_entries.rs'
                test.write_bytes(Path('oracle/entries.rs').read_bytes())
                result=subprocess.check_output(args,env=ctx,cwd=root,text=True)
                if root!=wd:
                    test.unlink()
                    stock=summary(result)
            assert stock==summary(result)
        seen=defaultdict(set)
        for line in path.read_text().splitlines():
            name,api=line.split('\t')
            seen[name].add(api)
        report[key]=dict(command=args,calls={k:sorted(v) for k,v in seen.items()},**summary(result))
    from bypass import reject,ledger
    ledger(report,Path(os.environ["RUST_TREE"]))
    try:report['bypasses']=reject(report,wd,env,out,profile)
    finally:test.unlink()
    Path('oracle/observed.json').write_text(json.dumps(report,indent=2)+'\n')
    return 0
if __name__=='__main__':raise SystemExit(run())
