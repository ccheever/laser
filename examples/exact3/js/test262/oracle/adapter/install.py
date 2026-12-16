"""Overlay the implementation in scratch. Never edit the reference or tests."""
from pathlib import Path
import json, re

here=Path(__file__).resolve().parent

def install(d,work):
    src=d/'src'
    # Only the generated ABI module may use unsafe code.
    (d/'build.rs').write_text('''
fn main() {
    println!("cargo:rerun-if-env-changed=T262_BINDINGS");
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=boundary.py");
    println!("cargo:rerun-if-changed=adapter-sources.json");
    let status=std::process::Command::new("python3").args(["-B","boundary.py"]).status().unwrap();
    assert!(status.success());
    println!("cargo:rustc-link-search=native={}", std::env::var("T262_LIB").unwrap());
    println!("cargo:rustc-link-lib=static=t262");
}
''')
    lib=src/'lib.rs'
    lib.write_text(lib.read_text().replace('#![forbid(unsafe_code)]','#![deny(unsafe_code)]')+
                   '\n#[allow(unsafe_code,unused_imports)] mod generated { include!(env!("T262_BINDINGS")); }\nuse generated::ffi;\n')

    def replace(file, start, end, body):
        path=src/(file+'.rs')
        s=path.read_text()
        a=s.index(start)
        b=s.index(end,a+len(start)) if end else len(s)
        path.write_text(s[:a]+body+'\n'+s[b:])

    def adapter(name):
        return (here/(name+'.rs')).read_text()

    replace('suite','pub fn selected','pub fn sample',
            'pub fn selected(path:&str)->bool { crate::ffi::t262_selected(path.as_bytes()).unwrap() }\n')
    replace('meta','pub fn parse',None,adapter('meta'))
    replace('meta','self.flags.iter()', '\n    }',
            adapter('flag'))
    replace('run','pub fn judge(',None,adapter('judge'))
    replace('run','pub fn verdict(', '/// Every run the suite',adapter('verdict'))
    replace('run','    let other = if profile.can_block', '    if let Some(name) = refused_call',adapter('plan'))
    replace('run','matches!(self, State::Passed | State::PassedStrict)','\n    }',
            'crate::ffi::t262_passed(self.index() as u32).unwrap()')
    replace('suite','use sha2::', 'use std::path','')
    replace('suite','hex(&Sha256::digest(&bytes))', '));','sha(&bytes)')
    replace('suite','fn hex(', 'pub fn fingerprint',adapter('digest'))
    replace('suite','const ENGINES:', 'pub struct Dir',adapter('suite'))
    replace('suite','list.len() != m.files', ' {\n        return Err(format!(',
            '!crate::ffi::t262_verify(found.as_bytes(),m.digest.as_bytes(),list.len() as u64,m.files as u64).unwrap()')
    replace('suite','let late = meta','        if owed > 0',
            'owed=crate::ffi::t262_sample_step(i as u32,owed,meta.negative.map_or(0,|n|n.phase as u32+1)).unwrap();')
    replace('suite','let ok = |t: &str|', '    let read =',
            'let ok=|t:&str| crate::ffi::t262_fits(t.as_bytes()).unwrap();')
    replace('totals','use sha2::','use std::collections','')
    replace('totals','use std::fmt::Write;', '/// Counts of each state','')
    replace('totals','pub fn directory',None,adapter('totals'))
    replace('cli','fn flat(', 'struct Worker',adapter('cli'))
    replace('cli','        let state = match w.lines.recv_timeout','        states.lock()',adapter('worker'))
    path=src/'cli.rs'
    s=path.read_text().replace('match args.first().map(String::as_str)', '''match crate::ffi::t262_command(
        args.first().map_or(&[],String::as_bytes),args.get(1).map_or(&[],String::as_bytes),args.len()>1).unwrap()''')
    for i,key in enumerate(['verify','run','worker'],1):
        s=s.replace(f'Some("{key}") =>', f'{i} =>')
    path.write_text(s)
    replace('cli','Some("sample") =>','        _ => Err(','''4=>sample(Path::new(&args[1])),
        5=>run_sample(engine,&args[1..]),''')
    replace('vm_api','        Self {\n            heap_bytes:', '    }\n}', '''        defaults(false,false)
''')
    with (src/'vm_api.rs').open('a') as f:
        f.write('''
pub(crate) fn defaults(runner:bool,images:bool)->Limits {
    let mut w=[0;4];
    assert!(crate::ffi::t262_limits(runner,images,&mut w).unwrap());
    Limits{heap_bytes:w[0] as usize,call_fuel:w[1],task_fuel:w[2],snapshot_holder_bytes:w[3] as usize}
}
''')
    replace('vm_api','        Self {\n            clock_ms:', '    }\n}', '''        let (mut random_seed,mut locale,mut zone)=([0;32],[0;2],[0;3]);
        assert!(crate::ffi::t262_session(&mut random_seed,&mut locale,&mut zone).unwrap());
        Self{clock_ms:0,random_seed,locale:String::from_utf8(locale.into()).unwrap(),
            time_zone:String::from_utf8(zone.into()).unwrap(),time_zone_rules:vec![]}
''')
    replace('vm_api','self.text == other','\n    }','crate::ffi::t262_thrown_equal(self.text.as_bytes(),other.as_bytes()).unwrap()')
    replace('run','let limits = if images', '        let mut realm =', 'let limits=crate::vm_api::defaults(true,images);')
    replace('ibex3','fn one_line(', 'fn unsupported(',adapter('engine'))
    replace('ibex3','const ES2024_UNSUPPORTED:', 'impl Engine for Ibex3Es2024','')
    for key,flag in [('Ibex3','false'),('Ibex3Es2024','true')]:
        start=f'impl Engine for {key} {{'
        replace('ibex3',start,'    fn compile(',start+'''
    type Realm=Realm;
    type Unit=Unit;
    fn name(&self)->&'static str {engine_name('''+flag+''')}
    fn profile(&self)->Profile {profile_for('''+flag+''')}
''')
    replace('ibex3','        match thrown\n', '\n    }\n}', '''        let end=crate::ffi::t262_thrown(thrown.text.as_bytes()).unwrap() as usize;
        match end {
            0=>(None,thrown.text.clone()),
            1=>(None,thrown.text[2..].into()),
            _=>(Some(thrown.text[1..end].into()),thrown.text[end+1..].into())
        }''')
    replace('ibex3','    fn run(&mut self, unit:', '    fn settle(',adapter('unit'))
    replace('ibex3','    let request = front_end(own', '\nimpl Engine for Ibex3',adapter('reject'))
    replace('ibex3','use std::collections::HashSet;', 'use std::rc::Rc;', '')
    replace('ibex3','/// The mark that opens','/// The `.ibc` units','')
    replace('ibex3',"impl ModuleResolver for Fixtures<'_, '_> {\n    fn resolve(&mut self, req: ResolveRequest<'_>) ->", 'fn options(', '')
    replace('ibex3','struct Fixtures<','enum Origin',adapter('graph'))
    replace('ibex3','    let mut graph = Fixtures {','    let message = match compiler','    let mut graph=Fixtures{program,state:Default::default(),rows:Vec::new(),data:Vec::new()};')
    replace('ibex3','                Failure::Thrown(format!', '            }\n            VmError::Verify','                Failure::Thrown(engine_text(5,&name,&message).into())')
    replace('ibex3','                out.push_str(line);','            }));','                out.push_str(&engine_text(6,line,""));')
    profile=(here.parent.parent/'ibex3.lsrk').read_text().split('return 0xffffffff')[0]
    literals=re.findall(r's:b"([^"]*)"',profile)+['']
    with (src/'ibex3.rs').open('a') as f:
        f.write("fn profile_view(b:&[u8])->&'static [&'static str]{match b{\n")
        for literal in literals:
            f.write('b'+json.dumps(literal)+'=>&'+json.dumps(literal.split())+',\n')
        f.write('_=>unreachable!()}}\n')
    replace('ibex3','        let kind = if vm.memory_exhausted()', '        self.retired = true;', '''        let error=match error{Some(VmError::OutOfMemory)=>1,Some(VmError::BudgetExceeded)=>2,_=>0};
        let kind=match crate::ffi::t262_limit(vm.memory_exhausted(),vm.budget_exhausted(),error).unwrap(){
            1=>LimitKind::Heap,2=>LimitKind::Fuel,_=>return None
        };''')
    replace('ibex3','let queued = vm.roots.microtasks.len() > before;', '    if queued', '''let queued=!crate::ffi::t262_pending(before as u64,vm.roots.microtasks.len() as u64).unwrap();''')
    replace('run','    let mut prelude = String::new();','    Ok(Made {',adapter('execute'))
    replace('run','    let mut host = Refusing;', '/// With this variable',adapter('realm'))
    replace('run','    let judged_before_run =', '    let source_type =', '''    let phase=meta.negative.as_ref().map_or(0,|n|n.phase as u32+1);
    if !crate::ffi::t262_scan(phase,names.is_empty()).unwrap(){return None;}''')
    replace('run','    if let Some(prefix) = profile','    let raw=meta.flag',
            '    if let Some(name)=exclusion(path,&profile,&meta){return Err(State::Unsupported(name));}')
    replace('run','format!("metadata: {e}")', ')),','context(4,"",&e)')
    replace('run','format!("calls {name}")','));','context(3,name,"")')
    with (src/'run.rs').open('a') as f:
        f.write(adapter('screen'))
    replace('cli','pub fn main_for', '        1 => suite::root()',adapter('main'))
    (src/'bin/test262-ibex3.rs').write_text('fn main() { exact_js_test262::cli::ibex3_main() }\n')
    (src/'bin/test262-ibex3-es2024.rs').write_text('fn main() { exact_js_test262::cli::es2024_main() }\n')
    replace('cli','        _ => Err(\n            "usage:', '/// Run one test', """        _=>Err(String::new()),
    };
    if let Err(e)=result{
        let mut dst=vec![0;(e.len()+256).min(u32::MAX as usize)];
        let rc=crate::ffi::t262_exit(command,e.as_bytes(),&mut dst).unwrap();
        eprint!("{}",std::str::from_utf8(&dst[..rc as u32 as usize]).unwrap());
        std::process::exit((rc>>32) as i32);
    }
}
""")
    replace('suite','fn git_dir(', 'pub fn verify(',adapter('git'))
    replace('suite','pub fn fixtures(', 'pub fn flagged(',adapter('fixtures'))
    replace('suite','pub fn manifest()', '/// The checkout', """pub fn manifest()->Manifest{
        let field=|n|crate::ffi::t262_manifest(MANIFEST.as_bytes(),n).unwrap();
        let text=|n|{let r=field(n);MANIFEST[(r>>32) as usize..r as u32 as usize].to_owned()};
        Manifest{commit:text(0),digest:text(1),files:field(2) as usize}
    }""")
    replace('suite','    out.sort();','    Ok(out)','    let out=ordered(out,1,|v|(&v.0,v.1,&v.2));')
    replace('suite','                    .to_string_lossy()', '                let bytes = std::fs::read',"""
                    .to_string_lossy().into_owned().into_bytes();
                let mut rel=rel;
                assert!(crate::ffi::t262_relative(&mut rel).unwrap());
                let rel=String::from_utf8(rel).unwrap();""")
    with (src/'suite.rs').open('a') as f:
        f.write(adapter('order'))
    replace('suite','if id != m.commit', ' {\n            return Err(format!("checkout',
            'if !crate::ffi::t262_verify(id.as_bytes(),m.commit.as_bytes(),0,0).unwrap()')
    replace('ibex3','    if program.kind == (Kind::Script { strict: false })',
            '    let host = compile_source(TEST_HOST','''    let kind=crate::ffi::t262_kind(program.kind==Kind::Module,program.kind==Kind::Script{strict:true}).unwrap();
    let base=crate::ffi::t262_compile_base(kind,u32::try_from(program.prelude_len).unwrap()).unwrap();
    if base==u64::MAX{
        return Err(Refused::Unsupported{code:"ibex3.sloppy-mode".into(),
            detail:"the realm runs strict code only".into(),at:None});
    }
    let base=base as usize;
    let (harness,own)=program.text.split_at(base);''')
    replace('run','Limits, Phase, ', 'Program, Refused};','Limits, ')
    replace('cli','use std::sync::atomic::','use std::sync::mpsc::','')
    replace('cli','    let next = AtomicUsize::new(0);','    let states = Mutex',
            '    let next=Mutex::new([0u64]);')
    replace('cli','(0..jobs.max(1))','.map(|_| s.spawn(drive))',
            '(0..crate::ffi::t262_threads(jobs as u64).unwrap())')
    replace('cli','    next: &AtomicUsize,','    states: &Mutex','    next: &Mutex<[u64;1]>,')
    replace('cli','        let i = next.fetch_add','        let w = match current', '''        let i=crate::ffi::t262_claim(&mut *next.lock().unwrap(),tests.len() as u64).unwrap() as usize;
        if i==tests.len(){break;}''')
    replace('cli','    let value = |name:', '    let started = Instant', '''    let mut data=Vec::new();
    let mut ends=Vec::new();
    for arg in args {
        data.extend_from_slice(arg.as_bytes());
        ends.push(u32::try_from(data.len()).unwrap());
    }
    let option=|key|args.get(crate::ffi::t262_option(&data,&ends,key).unwrap() as usize);
    let cores=std::thread::available_parallelism().map_or(1,|n|n.get());
    let jobs=crate::ffi::t262_jobs(option(0).map_or(&[],String::as_bytes),cores as u64).unwrap() as usize;''')
    replace('cli','use std::collections::BTreeMap;','use std::io::', 'use crate::ffi::{T262Row,T262Span};')
    replace('cli','    let mut features: BTreeMap','    let mut records', """    let mut feature_data=Vec::new();
    let mut features=Vec::new();""")
    replace('cli','            features.entry(f)', '        }\n        records', """            let lo=feature_data.len().try_into().unwrap();
            feature_data.extend_from_slice(f.as_bytes());
            let key=T262Span{lo,hi:feature_data.len().try_into().unwrap()};
            features.push(T262Row{key,tag:state.index() as u32});""")
    replace('cli','    for (r, n) in totals.ranked()', '    println!(\n        "\\n{} distinct', """    for (i,(r,n)) in totals.ranked().into_iter().enumerate(){
        let mut buf=vec![0;(r.len()*2+40).min(u32::MAX as usize)];
        let len=crate::ffi::t262_reason_row(i as u32,r.as_bytes(),n as u64,&mut buf).unwrap();
        if len==0 {break;}
        print!("{}",std::str::from_utf8(&buf[..len as usize]).unwrap());
    }""")
    replace('cli','    let mut by_fail:', '    if totals.counted()', """    let mut buf=vec![0;(feature_data.len()+4096).min(u32::MAX as usize)];
    let mut order=vec![0;features.len()];
    let len=crate::ffi::t262_features(&feature_data,&features,&mut order,&mut buf).unwrap();
    print!("{}",std::str::from_utf8(&buf[..len as usize]).unwrap());""")
    replace('cli','value("--records")',' {\n        std::fs::write','option(1)')
    replace('cli','args.iter().any(|a| a == "--write-ledger")',' {\n        return std::fs::write','option(2).is_some()')
    replace('ibex3','compile_source(TEST_HOST',', &script_options("host.js")','compile_source(&test_host()')
    with (src/'vm_api.rs').open('a') as f:
        f.write(adapter('door'))
    replace('vm_api','Arc::ptr_eq(&self.0, &other.0)','\n    }',
            'crate::ffi::t262_handle_equal(Arc::as_ptr(&self.0) as u64,Arc::as_ptr(&other.0) as u64).unwrap()')
    path=src/'ibex3.rs'
    s=path.read_text()
    s=s.replace('match export {','match crate::ffi::t262_export(export.as_bytes()).unwrap() {')
    s=s.replace('"run" => match self.unit.take()', '1 => match self.unit.take()')
    s=s.replace('"printed" => {','2 => {')
    s=s.replace('other => Err(Refusal::new("ibex3.export", format!("no export {other}")).into()),',
                '_ => Err(crate::vm_api::door(0,export).into()),')
    for event,tag in enumerate(['run','load','deliver','buffer','snapshot','retired','pending'],1):
        pattern=r'Refusal::new\(\s*"ibex3\.'+tag+r'",\s*"[^"]*",?\s*\)'
        s,n=re.subn(pattern,f'crate::vm_api::door({event},"")',s)
        assert n>0,tag
    path.write_text(s)
    replace('run','    let called = semantic.nodes()', '.iter().find_map(|node|', '''    let mut data=vec![];
    let mut ends=vec![];
    for name in names {
        data.extend_from_slice(name.as_bytes());
        ends.push(data.len().try_into().unwrap());
    }
    let called = semantic.nodes()''')
    replace('run','        let name = names.iter().find(', '    });\n    called',
            '''        let i=crate::ffi::t262_reference(global,id.name.as_str().as_bytes(),&data,&ends).unwrap();
        names.get(i as usize).copied()''')
    replace('run','    let refusal =\n        |step:', '    Ok(())\n}', '''    let refusal=|step,r:crate::vm_api::Refusal|call_text(step,&r.code,&r.message);
    let snapshot=realm.snapshot().map_err(|r|refusal(7,r))?;
    let image=R::encode_snapshot(&snapshot);
    drop(snapshot);
    let restored=realm.restore_in_session(&image,limits,None).map_err(|r|refusal(8,r))?;
    let again=restored.snapshot().map_err(|r|refusal(9,r))?;
    if !crate::ffi::t262_image_same(&R::encode_snapshot(&again).bytes,&image.bytes).unwrap(){
        return Err(call_text(6,"",""));
    }''')
    replace('run','End::Trapped(format!("panic: {text}"))','\n    });','End::Trapped(call_text(10,"",&text))')

    replace('cli','    let states = Mutex::new(vec![None;', '    let drive =', '''    let states:Mutex<Answers>=Mutex::new((
        vec![T262Answer::default();tests.len()],vec![Vec::new();tests.len()]));''')
    replace('cli','    let states = states.into_inner()', 'fn drive(', '''    let (rows,loans)=states.into_inner().unwrap();
    assert!(crate::ffi::t262_finished(&rows).unwrap(),"every test ran");
    Ok(rows.into_iter().zip(loans).map(|(r,b)|project(r,b)).collect())
}
''')
    replace('cli','    states: &Mutex<Vec<Option<State>>>', ') -> Result<(), String>', '    states: &Mutex<Answers>,')
    replace('cli','        states.lock().unwrap()[i] = Some(state);','    }\n    if let Some(w) = current','')
    with (src/'cli.rs').open('a') as f:
        f.write('type Answers=(Vec<crate::ffi::T262Answer>, Vec<Vec<u8>>);\n'+adapter('results'))

    for gate in ['boundary.py','adapter-sources.json']:
        (d/gate).write_bytes((here.parent/gate).read_bytes())
