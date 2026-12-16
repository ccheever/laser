"""Check the real crate separately from every example-side ABI control."""
import json, os, shutil, subprocess
from pathlib import Path

from adapter.cases import MARKERS,matrix,split_source

here=Path(__file__).resolve().parent

def crate_source(harvest):
    # Reuse the public calls, omitting both private recorders entirely.
    code=harvest.replace('include!("controls.rs");','').replace('    controls();','').replace('    shapes();','')
    code=code[:code.index('// Capture the private reference')]+code[code.index('fn csv('):]
    code=code[:code.index('fn shapes()')]+code[code.index('fn project_expr('):]
    code=code.replace('fn main() {','fn main() {\n    live::cases();',1)
    code+='\nmod live { include!("live.rs"); }\n'
    assert 'cl_ffi' not in code and 'shape_types.rs' not in code
    return code

def exercise(work,overlay,run,binary,tag,expected):
    trace=work/(tag+'_calls')
    if trace.exists(): shutil.rmtree(trace)
    trace.mkdir()
    os.environ['CL_EXPRESSIONS_TRACE']=str(trace)
    if tag=='crate':
        (work/'sequence').write_text('')
        os.environ['CL_EXPRESSIONS_SEQUENCE']=str(work/'sequence')
    observed=run(tag+'_vectors',binary,cwd=overlay)
    os.environ.pop('CL_EXPRESSIONS_SEQUENCE',None)
    assert observed==expected,tag+' differs from unmodified Rust'
    called={f.name for f in trace.iterdir()}
    assert called
    failed=[]
    for name in sorted(called):
        marker=trace/name
        marker.unlink()
        env=dict(os.environ,CL_EXPRESSIONS_SKIP=name)
        if tag=='crate': env['CL_EXPRESSIONS_LIVE']='1'
        p=subprocess.run([binary],cwd=overlay,env=env,stdout=subprocess.PIPE,
                         stderr=subprocess.STDOUT,text=True,timeout=90)
        assert not marker.exists(),name
        assert p.returncode or p.stdout!=observed,(tag,'bypass survived',name)
        failed.append(dict(name=name,status=p.returncode,answers_changed=p.stdout!=observed))
    print(tag,len(observed.splitlines()),'records, rejected',len(failed),'bypasses',flush=True)
    return dict(compared=len(observed.splitlines()),bypasses_rejected=failed),called

def probes(work,overlay,run):
    for key in ('CL_EXPRESSIONS_TRACE','CL_EXPRESSIONS_SKIP','CL_EXPRESSIONS_LIVE','CL_EXPRESSIONS_CORRUPT','CL_EXPRESSIONS_RANGE','CL_EXPRESSIONS_SEQUENCE','CL_EXPRESSIONS_SECOND'):
        os.environ.pop(key,None)
    directory=overlay/'contract/lower/examples'
    directory.mkdir(exist_ok=True)
    sample=directory/'expressions_harvest'
    live=directory/'expressions_live'
    sample.mkdir()
    live.mkdir()
    for key in ['reveal.txt','projection.rs']:
        shutil.copy(work/key,sample/key)
    for key in ['reveal.txt','origin.txt','live.rs']:
        shutil.copy(work/key,live/key)
    assert 'cl_ffi' not in (live/'live.rs').read_text()
    (live/'live.rs').write_text((live/'live.rs').read_text().replace('fn main() {','pub fn cases() {'))
    shutil.copy(here/'shape_types.rs',sample/'shape_types.rs')
    from controls import adapted
    (sample/'controls.rs').write_text(adapted)
    code=(work/'harvest.rs').read_text()
    public=crate_source(code)
    (live/'main.rs').write_text(MARKERS+public)
    split=directory/'expressions_split'
    shutil.copytree(live,split)
    (split/'main.rs').write_text(split_source(public))
    code=code.replace('        println!("status', '        assert_eq!(cl_ffi::cl_expr_status(name.as_bytes(),1,kind).unwrap(),((ret as u64)<<32)|op as u64);\n        println!("status')
    # Include the public ternary refusals here too. The TSV alone does
    # not exercise an open ternary, so it cannot prove the clear call.
    shutil.copy(live/'live.rs',sample/'live.rs')
    shutil.copy(live/'origin.txt',sample/'origin.txt')
    code=code.replace('fn main() {','fn main() {\n    live::cases();',1)
    (sample/'main.rs').write_text(code+'\nmod live { include!("live.rs"); }\n')
    cmd='cargo build --offline --locked -p contract-lower --example expressions_harvest --example expressions_live --example expressions_split --message-format=json'
    data=run('adapted_build',*cmd.split(),cwd=overlay)
    binaries={obj['target']['name']:obj['executable'] for line in data.splitlines() if line.startswith('{')
              for obj in [json.loads(line)] if obj.get('executable')}
    stock=(work/'harvest.log').read_text()
    expected=(work/'live.log').read_text()+''.join(row for row in stock.splitlines(True)
               if row.partition('\t')[0] not in ('guards','limit','shape'))
    crate,reached=exercise(work,overlay,run,binaries['expressions_live'],'crate',expected)
    crate['case_probes']=matrix(work,overlay,binaries,expected,reached)
    print('Case probes',crate['case_probes'],flush=True)
    corrupt=[]
    for name in ('cl_expr_typed','cl_expr_finish'):
        marker=work/'crate_calls'/name
        marker.unlink(missing_ok=True)
        p=subprocess.run([binaries['expressions_live']],cwd=overlay,
            env=dict(os.environ,CL_EXPRESSIONS_CORRUPT=name),
            stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=90)
        assert marker.exists() and (p.returncode or p.stdout!=expected),('Code replacement survived',name)
        corrupt.append(dict(name=name,status=p.returncode,answers_changed=p.stdout!=expected))
    crate['offset_replacements_rejected']=corrupt
    direct,called=exercise(work,overlay,run,binaries['expressions_harvest'],'adapted',(work/'live.log').read_text()+stock)
    # reads_write is a K-internal helper called from the live write scan.
    # A direct control for it cannot count as evidence for the caller.
    expected_entries=set((here/'entries.txt').read_text().splitlines())
    assert reached==expected_entries,('crate coverage',reached^expected_entries)
    assert called==expected_entries|{'cl_expr_reads_write'},('control coverage',called^expected_entries)
    crate['reference_command']='rustc -O live.rs && ./live'
    crate['public_cases']=len((work/'live.log').read_text().splitlines())
    crate['refusal_substitutions']=['cl_expr_budget','ct_collections_shape']
    direct.update(command=cmd,crate=crate)
    return direct
