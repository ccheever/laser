from pathlib import Path
import re,os,shutil,json

def owner_source(name):
    shared=Path('../shared')
    code='from "types.lsrk" import AppleDrawing, AppleRevision, AppleRowInfo, AppleDrawCommand, AppleFrame, AppleSession, AppleHeld, AppleSpan, AppleRequest, AppleCompletion\n'
    for file in ['hooks','frames','retirements','sessions','revisions']:
        src=(shared/(file+'.lsrk')).read_text()
        if file=='sessions':src=src.split('// The caller lends')[0]
        code+=re.sub('^from .*|^pub ','',src,flags=re.M)+'\n'
    from join import take
    code+=take('num/writer','num_bytes')+'\n'
    return code+Path('owner/'+name+'.lsrk').read_text()

def owners(run,laser,work):
    result={}
    for name in ['worker']:
        (work/(name+'.lsrk')).write_text(owner_source(name))
        info=json.loads(run([laser,'build',name+'.lsrk','--owner','AppleCanvas'+name.title(),'--release','--lean',
            '--emit-abi',name+'abi','--static-lib','libapple_canvas_'+name+'.a','--json']))
        assert info['verification_mode']=='lean4'
        approved=info['lean_ir']['approved']
        result[name]=dict(approved=approved,residual=info['lean_ir']['total']-approved)
        if os.environ.get('APPLE_LIBRARIES'):
            with Path(os.environ['APPLE_LIBRARIES']).open('a') as manifest:
                manifest.write(str(work/('libapple_canvas_'+name+'.a'))+'\n')
    return result

def challenges(run, work):
    # Generate the entry list from the binding, so adding a method also
    # adds both challenges. Run the same Rust schedule on each variant.
    source=(work/'workerabi/worker.rs').read_text()
    entries=[]
    def probe(m):
        signature,name,body=m.groups()
        entries.append(name)
        poison={'pump':'0','message':'1'}.get(name)
        control='' if poison is None else f'if std::env::args().nth(1).as_deref()==Some("stock-{name}") {{return Ok({poison});}}'

        return signature+'''
        if std::env::args().nth(1).as_deref()==Some("skip-'''+name+'''") {return Ok(Default::default());}
        let answer=(|| {'''+body+'''
        })();
        if std::env::args().nth(1).as_deref()==Some("replace-'''+name+'''") {return Ok(Default::default());}
        '''+control+'''
        answer
    }'''
    instrumented=re.sub(r'(    pub fn r#(\w+)\([^\n]*\{)(.*?)\n    }',probe,source,flags=re.S)
    assert entries
    (work/'worker_probe.rs').write_text(instrumented)
    code=driver().replace('workerabi/worker.rs','worker_probe.rs')
    routing='''fn main(){
        if let Some(arg)=std::env::args().nth(1) {
            if arg.starts_with("stock-") {return compare_fallback(&arg,std::env::args().nth(2).is_some())}
        }'''
    (work/'owner_controls.rs').write_text(code.replace('fn main() {',routing)+contrasts())
    run(['rustc','--edition=2021','--cfg','exact_canvas_measure','-O','owner_controls.rs','-Lnative=.','-lstatic=apple_canvas_worker','-o','owner_controls'])
    run(['./owner_controls'])
    for fn in entries:
        for how in ['skip','replace']:
            run(['./owner_controls',how+'-'+fn],fail=True)
    stock=['pump','message']
    for fn in stock:
        cmd=['./owner_controls','stock-'+fn]
        run(cmd)
        run(cmd+['swap'],fail=True)
    return dict(stock_substitutions=stock,stock_refused=len(stock),entries=entries,skipped=len(entries),replaced=len(entries))

def driver(counts=None):
    rust=Path(os.environ['RUST_TREE'])/'apple/canvas/session.rs'
    source=rust.read_text()
    stock=source[source.index('    fn pump('):source.index('    fn take(')]
    model=(rust.parents[2]/'model/src/protocol.rs').read_text()
    names=model.split('verdicts! {',1)[1].split('}',1)[0]
    phrases=re.findall(r'"(.*?\{(?:verdict|reason):\?\}.*?)"',source)
    assert len(phrases)==4 and len(re.findall(r'\w+',names))==22
    templates=''.join('assert_eq!(canvas_message('+str(i)+',v as u32,""),format!("'+phrases[j].replace('reason:?','verdict:?')+'"));' for i,j in enumerate([3,2,1,0]))
    mock=Path('oracle/pump.rs').read_text()+Path('oracle/adapter/message.rs').read_text()+'\n'
    mock+='use worker as canvas_worker;\n'
    mock+='# [derive(Debug, Clone, Copy)] enum Verdict { '+names+' }\n'
    mock+='fn diagnostics(){for v in ['+','.join('Verdict::'+n for n in re.findall(r'\w+',names))+']{ let verdict=v;'+templates+'}}\n'
    if counts is not None:
        counts['verdict_messages']=len(phrases)*len(re.findall(r'\w+',names))
        counts['pump_traces']=int(re.search(r'compare_pumps\((\d+)\)',Path('oracle/worker.rs').read_text())[1])
    return (mock.replace('    // INSERT STOCK',stock)
                .replace('    // INSERT ADAPTER',Path('oracle/adapter/charge.rs').read_text()+'\n'+Path('oracle/adapter/pump.rs').read_text()+'\n')
             + Path('oracle/worker.rs').read_text())

def contrasts():
    return '''
fn compare_fallback(name:&str,swap:bool) {
    if name=="stock-message" {
        let verdict=Verdict::Queued;
        let actual=canvas_message(0,verdict as u32,"");
        let rust=format!("turn {verdict:?}; inspect the engine record");
        assert_eq!(if swap {rust} else {actual},"t");
        return;
    }
    let mut e=Interim::default();
    e.fail=true;
    let mut f=e.clone();
    let rust=Stock::default().pump(&mut e);
    assert!(rust.is_err());
    let mut state=worker::host::Session::new(1).unwrap();
    state.create(0).unwrap();
    assert!(state.open(0,1,7).unwrap());
    let mut b=Adapted{worker:Worker::default(),replies:Replies::default(),state:RefCell::new(state)};
    let actual=b.pump(&mut f);
    assert_eq!(if swap {rust} else {actual},Ok(()));
}
'''
