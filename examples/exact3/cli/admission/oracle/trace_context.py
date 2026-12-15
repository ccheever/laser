"""Record only borrowed arguments, provider requests and raw completions.
Expected published ranges come separately from the unmodified Rust consumer.
The instrumented program is compiled after the ordinary adapter comparison.
"""
from pathlib import Path
import json,os

def instrument(text):
    def once(src,dst):
        nonlocal text
        assert text.count(src)==1,(src,text.count(src))
        text=text.replace(src,dst)
    once('let mut points = Vec::new();','''let mut points = Vec::new();
    if fault("replace_requests") {requests=vec![0];}
    let loans=serde_json::json!([key,ctx.host,listed,missing,ids,tables.p,tables.text,
                                 plan.code,extra,names,requests]);''')
    once('let mut requests = vec![0; 16];','''if fault("skip_requests") { return vec![]; }
    let mut requests = vec![0; 16];''')
    once('let n = k::xcli_admit_ranges(','''if !missing {
        use std::io::Write;
        if let Ok(file)=std::env::var("XCLI_TRACE"){
            let mut f=std::fs::OpenOptions::new().create(true).append(true).open(file).unwrap();
            writeln!(f,"{}",serde_json::json!([loans,paths,text,files,points])).unwrap();
        }
    }
    if fault("skip_ranges"){ return result; }
    let n = k::xcli_admit_ranges(''')
    once('    let mut r = Reader(&d[..usize::try_from(n).unwrap()]);\n    while !r.0.is_empty()', '''    let n=if fault("replace_ranges"){0}else{n};
    let mut r = Reader(&d[..usize::try_from(n).unwrap()]);
    while !r.0.is_empty()''')
    once('let n = k::xcli_admit_locale(root, name, &mut d).unwrap();','''if fault("skip_locale") {continue}
                    let n = k::xcli_admit_locale(root, name, &mut d).unwrap();
                    if fault("replace_locale") {d[4]=b'x';}''')
    once('while k::xcli_admit_next','while !fault("skip_next") && k::xcli_admit_next')
    once('cursor = reply[0] as u32;', '''if fault("replace_next"){reply[1]=99;}
        cursor = reply[0] as u32;''')
    return text+'''
fn fault(name:&str)->bool{std::env::var("XCLI_FAULT").as_deref()==Ok(name)}
'''

def trace(run,oracle,w,original,capture=False):
    path=w/'check_admit.rs'
    path.write_text(instrument(path.read_text()))
    run.link(w/'context_cases.rs','tracecontext','--cfg','typed','-L','.','-lstatic=manual')
    data=w/'context-trace.jsonl'
    data.unlink(missing_ok=True)
    os.environ['XCLI_TRACE']=str(data)
    try:assert run.run(w/'tracecontext')==original
    finally:del os.environ['XCLI_TRACE']
    denied=[]
    for op in ['requests','ranges','locale','next']:
        for mode in ['skip','replace']:
            fault=mode+'_'+op
            os.environ['XCLI_FAULT']=fault
            try:actual=run.run(w/'tracecontext')
            finally:del os.environ['XCLI_FAULT']
            assert actual!=original,fault
            denied.append(fault)
    print('Refused adapter faults',denied,flush=True)
    run.report['context_faults']=denied
    encode(data,oracle,original,capture)

def encode(data,oracle,original,capture):
    expected=[r for r in map(json.loads,original.splitlines()) if r[1]!='missing']
    rows=list(map(json.loads,data.read_text().splitlines()))
    assert len(rows)==len(expected)
    plans={}
    frames=[]
    for (loan,paths,text,files,points),(case,label,host,key,locations) in zip(rows,expected):
        k,h,listed,missing,ids,p,strings,pool,extra,names,requests=loan
        assert (host,key or '',True,False)==(h,k,listed,missing)
        # Preserve absolute vs relative path identity and the complete
        # suffix. Only test workspace and source checkout prefixes vary.
        joined=bytearray()
        for i in range(0,len(files),4):
            offset,size=files[i:i+2]
            name=bytes(paths[offset:offset+size])
            for prefix,replacement in [(data.parent.resolve(),b'/$WORK'),(Path(os.environ['RUST_TREE']).resolve(),b'/$TREE')]:
                prefix=os.fsencode(prefix)
                if name.startswith(prefix+b'/'):
                    name=replacement+name[len(prefix):]
                    break
            files[i:i+2]=[len(joined),len(name)]
            joined.extend(name)
        plan=[p,strings,pool,extra,names,list(joined),text,files]
        assert plans.setdefault(case,plan)==plan
        frames.append([case,k,h,ids,requests,points])
    raw=json.dumps([plans,frames],separators=(',',':'))+'\n'
    dest=oracle/'context-inputs.json'
    if capture:dest.write_text(raw)
    assert raw==dest.read_text()
