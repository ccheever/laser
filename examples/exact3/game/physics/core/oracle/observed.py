"""Independently observe successful K calls per test. The gate uses plain bindings."""
from collections import defaultdict
from pathlib import Path
import hashlib,json,os,re,subprocess
from extended import summary
s=Path(os.environ['S'])
wd=s/'overlay/game'
out=s/'observe'
out.mkdir(exist_ok=True)
# Cache a skip choice per binding. Each test thread logs only the first
# successful return per operation, including the row id for fixed codecs.
def instrument(m):
    api=m[1]
    field={'pc_math':'op','pc_lanes':'op','pc_settings':'op',
           'pc_row_encode':'row','pc_row_decode':'row'}.get(api)
    selector='Some('+field+')' if field else 'None'
    prefix=m[0].replace("{\n","{\n"+"""
    let operation:Option<u32>=SELECTOR;
    static SKIP:std::sync::OnceLock<Option<Option<u32>>>=std::sync::OnceLock::new();
    if let Some(skip)=*SKIP.get_or_init(||{
        let v=std::env::var("PC_SKIP_K").ok()?;
        if v=="API" {return Some(None);}
        Some(Some(v.strip_prefix("API.")?.parse().ok()?))
    }) {
        if skip.is_none() || skip==operation {
            use std::io::Write;
            let fault=std::env::var("PC_SKIP_K").unwrap();
            writeln!(std::fs::OpenOptions::new().append(true).open(std::env::var_os("PC_CALLS").unwrap()).unwrap(),"!{}",fault).unwrap();
            return Err(LaserError::ContractViolation);
        }
    }
""".replace("SELECTOR",selector).replace("API",api),1)
    # A second fault mode changes a successful result. An adapter which
    # calls K for appearances and substitutes its own answer must fail.
    if api in ('pc_math','pc_lanes','pc_request_finish'):
        change=('out_ret.lo.x=-out_ret.lo.x;' if api=='pc_request_finish'
                else 'dst[if op==5 {3} else {0}]^=0x80000000;' if api=='pc_math'
                else 'dst[0]^=0x80000000;')
        prefix+=r"""
    static FLIP:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
    if let Some(wanted)=FLIP.get_or_init(||std::env::var("PC_FLIP_K").ok()) {
        let name=operation.map_or_else(||"API".to_owned(),|op|format!("API.{}",op));
        if *wanted==name {
            use std::io::Write;
            CHANGE
            writeln!(std::fs::OpenOptions::new().append(true).open(std::env::var_os("PC_CALLS").unwrap()).unwrap(),"~{}",name).unwrap();
        }
    }
""".replace("API",api).replace("CHANGE",change)
    return prefix+r'''
    std::thread_local! { static SEEN:std::cell::Cell<u64>=const {std::cell::Cell::new(0)}; }
    SEEN.with(|flag| {
        let bit=operation.map_or(1,|op|2u64<<op);
        let old=flag.get();
        if old&bit==0 {
            flag.set(old|bit|1);
            use std::io::Write;
            if let Some(name)=std::thread::current().name(){
                let mut lines=String::new();
                if old==0 {lines.push_str(&format!("{}\tAPI\n",name));}
                if let Some(op)=operation {lines.push_str(&format!("{}\tAPI.{}\n",name,op));}
                std::fs::OpenOptions::new().append(true).open(std::env::var_os("PC_CALLS").unwrap())
                    .unwrap().write_all(lines.as_bytes()).unwrap();
            }
        }
    });'''.replace("API",api)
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
