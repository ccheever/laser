from pathlib import Path
import re,os,shutil,json

def owner_source(name):
    shared=Path('../shared')
    code='from "types.lsrk" import AppleDrawing, AppleRevision, AppleRowInfo, AppleDrawCommand, AppleFrame, AppleSession, AppleHeld, AppleSpan\n'
    for file in ['frames','retirements','sessions','revisions']:
        src=(shared/(file+'.lsrk')).read_text()
        if file=='sessions':src=src.split('// The caller lends')[0]
        code+=re.sub('^from .*|^pub ','',src,flags=re.M)+'\n'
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
        return signature+'''
        if std::env::args().nth(1).as_deref()==Some("skip-'''+name+'''") {return Ok(Default::default());}
        let answer=(|| {'''+body+'''
        })();
        if std::env::args().nth(1).as_deref()==Some("replace-'''+name+'''") {return Ok(Default::default());}
        answer
    }'''
    instrumented=re.sub(r'(    pub fn r#(\w+)\([^\n]*\{)(.*?)\n    }',probe,source,flags=re.S)
    assert entries
    (work/'worker_probe.rs').write_text(instrumented)
    (work/'owner_controls.rs').write_text(Path('oracle/worker.rs').read_text().replace('workerabi/worker.rs','worker_probe.rs'))
    run(['rustc','--edition=2021','-O','owner_controls.rs','-Lnative=.','-lstatic=apple_canvas_worker','-o','owner_controls'])
    run(['./owner_controls'])
    for fn in entries:
        for how in ['skip','replace']:
            run(['./owner_controls',how+'-'+fn],fail=True)
    return dict(entries=entries,skipped=len(entries),replaced=len(entries))
