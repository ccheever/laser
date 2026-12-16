"""Exercise all landed adapters over the single combined static library."""
import importlib.util
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import sys

target=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'file_host_overlay'
target.mkdir(parents=True,exist_ok=True)
os.environ['CARGO_TARGET_DIR']=str(target)
os.environ['TMPDIR']=str(target)
os.environ['RUST_TEST_THREADS']='2'
sys.path.insert(0,'oracle')
import combined
import integrate
import run

work=run.work
info=run.evidence['rung3']


def adapters():
    patches=[]
    functions={}
    for name in combined.groups():
        if not Path(name,'oracle/adapter/cases.py').exists():
            continue
        spec=importlib.util.spec_from_file_location('overlay_'+name,'oracle/group.py')
        module=importlib.util.module_from_spec(spec)
        args=sys.argv
        sys.argv=['oracle/group.py',name]
        try:
            spec.loader.exec_module(module)
            module.setup()
        finally:
            sys.argv=args
        assert not set(functions).intersection(module.signatures)
        functions.update(module.signatures)
        patches.extend(module.patches)
        info.setdefault('adapters',{})[name]=list(module.signatures)
    return patches,functions


def replace(crate,patches,functions):
    for file,old,new in patches:
        path=crate/file
        text=path.read_text()
        assert text.count(old)==1,(file,old)
        path.write_text(text.replace(old,new))
    bridge=[]
    for name,(params,ret) in functions.items():
        fields=', '.join(f'{k}: {t}' for k,t in params)
        args=', '.join(k for k,t in params)
        bridge.append(f'pub fn {name}({fields})->{ret} {{ fh_k::{name}({args}).unwrap() }}')
    (crate/'src/fh_calls.rs').write_text('\n'.join(bridge)+'\n')
    with (crate/'src/lib.rs').open('a') as stream:
        stream.write('\nmod fh_calls;\n')


def overlay():
    run.toolchain()
    patches,functions=adapters()
    order=list(combined.info['groups'])
    combined.join(order,combined.records())
    shutil.copyfile(combined.work/'libjoined.a',work/'libfh.a')
    text=(combined.work/'joined.rs').read_text()
    # Mark the first successful dispatch per function and thread, after
    # checking the native status. Per-group checks audit negative controls.
    # The retirement driver borrows records directly through the ABI.
    # It has no scalar fh_calls wrapper for these three bindings.
    direct=['retirement_step','retirement_event','retirement_at']
    info['direct']=direct
    instrumented=list(functions)+direct
    assert len(set(instrumented))==len(instrumented)
    for name in instrumented:
        pos=text.index('pub fn '+name+'(')
        insert=text.index('    Ok(out_ret)',pos)
        text=text[:insert]+f'''
    thread_local! {{ static MARK: std::cell::Cell<bool> = const {{std::cell::Cell::new(false)}}; }}
    if !MARK.replace(true) {{
        if let Some(dir)=std::env::var_os("FH_OVERLAY") {{
            let thread=std::thread::current();
            let file=format!("{{}}-{{:?}}-{name}",std::process::id(),thread.id());
            std::fs::write(std::path::Path::new(&dir).join(file),
                thread.name().unwrap_or("")).unwrap();
        }}
    }}
'''+text[insert:]
    # Numbered stores now call wh_rate through wh_debt. The separate
    # fh_browser_charge bound is compiled under observe. Require a successful dispatch in the
    # actual pacing workload as well as the generated differential.
    pos=text.index('pub fn fh_browser_charge(')
    insert=text.index('    Ok(out_ret)',pos)
    text=text[:insert]+"""
    if bound {
        thread_local! { static BOUND: std::cell::Cell<bool> = const {std::cell::Cell::new(false)}; }
        if !BOUND.replace(true) {
            if let Some(dir)=std::env::var_os("FH_BOUND") {
                let t=std::thread::current();
                let file=format!("{}-{:?}",std::process::id(),t.id());
                std::fs::write(std::path::Path::new(&dir).join(file),
                    t.name().unwrap_or("")).unwrap();
            }
        }
    }
"""+text[insert:]
    import directory_trace
    text=directory_trace.instrument(text,work)
    ledger=runpy.run_path('store/oracle/ledger.py')
    (work/'host.rs').write_text(ledger['instrument'](text))
    ledger['capture'](work)
    root=integrate.prepare(work,run.workspace,run.run,info)
    replace(root/'store/file-host',patches,functions)
    capture=work/'observed'
    capture.mkdir(exist_ok=True)
    for p in capture.iterdir():p.unlink()
    os.environ['FH_OVERLAY']=str(capture)
    for dependent in (False,True):
        integrate.suite(work,root,dependent,run.run,info)
    # Skip the separate harness=false comparison target. It is a benchmark.
    args=['cargo','test','--offline','--locked','--release','--no-fail-fast',
          '-p','exact-store-file-host','--features','observe','--test','files','--test','descriptors']
    bounds=work/'bounds'
    bounds.mkdir(exist_ok=True)
    for p in bounds.iterdir(): p.unlink()
    os.environ['FH_BOUND']=str(bounds)
    out=run.run('rung3',*args,cwd=root)
    witness='pace::strict_fill_stays_inside_the_log_bounds'
    assert 'test '+witness+' ... ok' in out
    info['bound_witnesses']=sorted({p.read_text() for p in bounds.iterdir()})
    assert witness in info['bound_witnesses'],info['bound_witnesses']
    (work/'observe.log').write_text(out)
    stats=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;',out)
    assert stats and all(f=='0' for _,f,_ in stats)
    info['observe']=dict(passed=sum(int(n) for n,_,_ in stats),ignored=sum(int(n) for _,_,n in stats))
    print(info['observe'])
    info['directory_trace']=directory_trace.observations(work)
    info['ledger_hits']=ledger['hits'](work)
    hits={name:0 for name in instrumented}
    for p in capture.iterdir():
        hits[p.name.split('-')[-1]]+=1
    info['observed']=hits
    assert all(hits.values()),[name for name,n in hits.items() if n==0]
    info['scope']='Core plus all listed adapters in one integrated build'
    print('Observed',len(hits),'group bindings alongside core')


def overlay_record(evidence):
    # setup() on each adapter sets metadata for a standalone run. Only
    # the joined source digest describes the actual combined library.
    data=dict(evidence)
    for key in ('group','sources','sha256'):
        data.pop(key,None)
    joined=dict(data['joined'])
    joined['order']=list(joined.pop('groups'))
    data['joined']=joined
    return data


if __name__=='__main__':
    if sys.argv[1:]==['preflight']:
        patches,functions=adapters()
        crate=run.workspace(work/'preflight')
        replace(crate,patches,functions)
        print(len(patches),'reference patches',len(functions),'bindings')
    else:
        try:
            overlay()
        except Exception as err:
            run.evidence['failure']=str(err)
            raise
        finally:
            Path('overlay.json').write_text(json.dumps(overlay_record(run.evidence),indent=2)+'\n')
