"""Independently observe successful K calls per test. The gate uses plain bindings."""
from collections import defaultdict
from pathlib import Path
import hashlib,json,os,re,subprocess
from extended import summary
from flip import flip,structs
s=Path(os.environ['S'])
wd=s/'overlay/game'
out=s/'observe'
out.mkdir(exist_ok=True)
# Cache a skip choice per binding. Each test thread logs only the first
# successful return per operation, including the row id for fixed codecs.
def instrument(m,records):
    api=m[1]
    field={'pc_math':'op','pc_lanes':'op','pc_settings':'op',
           'pc_row_encode':'row','pc_row_decode':'row'}.get(api)
    selector='Some('+field+')' if field else 'None'
    args=m[0].split('(',1)[1].split(')',1)[0].split(', ')
    values=[]
    for arg in args:
        if not arg:continue
        name,ty=arg.split(': ')
        if '[' in ty:values.append(f'({name}.len(),&{name}[..{name}.len().min(8)])')
        else:values.append('&'+name)
    trace='format!("API'+' {:?}'*len(values)+'",'+','.join(values)+')'
    prefix=m[0].replace("{\n","{\n"+"""
    if crate::pc_trace_next() {
        use std::io::Write;
        writeln!(std::fs::OpenOptions::new().append(true).open(std::env::var_os("PC_CALLS").unwrap()).unwrap(),"@{}",TRACE).unwrap();
    }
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
""".replace("TRACE",trace).replace("SELECTOR",selector).replace("API",api),1)
    # A second fault mode changes a successful result. An adapter which
    # calls K for appearances and substitutes its own answer must fail.
    change=flip(api,m[0],records)
    prefix+=r"""
    static FLIP:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
    if let Some(wanted)=FLIP.get_or_init(||std::env::var("PC_FLIP_K").ok()) {
        let name=operation.map_or_else(||"API".to_owned(),|op|format!("API.{}",op));
        static INJECTED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
        if ELIGIBLE && (wanted==&name || wanted=="API") && !INJECTED.swap(true,std::sync::atomic::Ordering::Relaxed) {
            use std::io::Write;
            if std::env::var_os("PC_EFFECT").is_some() {crate::pc_trace_start();}
            if std::env::var_os("PC_REFERENCE").is_none() {CHANGE}
            writeln!(std::fs::OpenOptions::new().append(true).open(std::env::var_os("PC_CALLS").unwrap()).unwrap(),"~{}",wanted).unwrap();
        }
    }
""".replace("API",api).replace("CHANGE",change).replace("ELIGIBLE","out_ret" if api=="pc_owed_accept_request" else "true")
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
TRACE_HELPER='''
std::thread_local! {static PC_FOLLOW:std::cell::Cell<usize>=const {std::cell::Cell::new(0)};}
fn pc_trace_start(){ PC_FOLLOW.with(|n|n.set(64)); }
fn pc_trace_next()->bool {
    PC_FOLLOW.with(|n| {
        if n.get()==0{return false}
        n.set(n.get()-1);
        true
    })
}
'''
def run():
    for key in ('PC_SKIP_K','PC_FLIP_K','PC_EFFECT','PC_REFERENCE','PC_CALLS'):
        os.environ.pop(key,None)
    originals={}
    try:
        for root in (s/'stock/game',wd):
            for dest,fixture in [('src/tier_sweep_paths_tests.rs','sweep'),('tests/shared/index_queries.rs','query')]:
                path=root/'physics/core'/dest
                originals[path]=path.read_bytes()
                path.write_bytes(originals[path]+Path('oracle/'+fixture+'_contract.rs').read_bytes())
        return observe()
    finally:
        for path,content in originals.items():path.write_bytes(content)

def observe():
    abi=(s/'abi/pc.rs').read_text()
    records=structs(abi)
    code,n=re.subn(r'(?ms)^pub fn (pc_\w+)\([^\n]+?\{\n(?:(?!^\}).)*?LaserError::from_status\(st\)\?;',lambda m:instrument(m,records),abi)
    assert n==len(re.findall(r'(?m)^pub fn pc_',abi)) and n
    (out/'tracked.rs').write_text(code+TRACE_HELPER)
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
    paired=['cargo','test','--offline','--locked','-p','exact-game-physics-2d',
            '-p','exact-game-physics-3d','--lib','pc_contract_']
    baseline=summary(subprocess.check_output(paired,cwd=s/'stock/game',text=True))
    assert sum(status=='ok' for _,status in baseline['tests'])==6,baseline
    report['stock_contracts']=dict(command=paired,**baseline)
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
                dest=out/('joint-live' if root==wd else 'joint-stock')
                dest.unlink(missing_ok=True)
                ctx=dict(ctx,PC_JOINT_TRACE=str(dest),PC_JOINT_N='100000')
                result=subprocess.check_output(args,env=ctx,cwd=root,text=True)
                if root!=wd:
                    test.unlink()
                    stock=summary(result)
            assert stock==summary(result)
            stock_rows=(out/'joint-stock').read_bytes()
            assert len(stock_rows)>=300000 and stock_rows==(out/'joint-live').read_bytes()
            report['joint_changes']=dict(trials=100000,rows_per_trial=10,bytes=len(stock_rows),
                sha256=hashlib.sha256(stock_rows).hexdigest())
        seen=defaultdict(set)
        for line in path.read_text().splitlines():
            name,api=line.split('\t')
            seen[name].add(api)
        report[key]=dict(command=args,calls={k:sorted(v) for k,v in seen.items()},**summary(result))
    from grid import run as grid_run
    grid_run(report,wd,env,out,s)
    from bypass import reject,ledger
    ledger(report,Path(os.environ["RUST_TREE"]))
    from low_control import substitution
    try:
        report['bypasses']=reject(report,wd,env,out,profile)
        report['substitution']=substitution(lib,out,env)
    finally:test.unlink()
    Path('oracle/observed.json').write_text(json.dumps(report,indent=2)+'\n')
    return 0
if __name__=='__main__':raise SystemExit(run())
