"""Assemble the lead's published modules without duplicating the base table."""
import csv,hashlib,json,os,re,shlex,shutil,subprocess,sys
from pathlib import Path

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def stage(root,work,source):
    shared=('functions','occurrences','typed','locals','scope_walk','facts','checked_job','syntax_index','admission')
    types=('lexical','checked','checked_shapes','inferred','ternaries')
    for name in types+('document',):
        group='syntax' if name=='document' else 'types'
        src=(root if group=='syntax' else root.parent)/'vendor/contract'/group/'shared'/(name+'.lsrk')
        assert src.read_bytes()==(root.parents[1]/group/'shared'/src.name).read_bytes(),src
        shutil.copyfile(src,work/src.name)
    for name in shared:
        shutil.copyfile(root.parent/'shared'/(name+'.lsrk'),work/(name+'.lsrk'))
    shutil.copyfile(root.parent/'vendor/base/table.lsrk',work/'table.lsrk')
    table=(work/'table.lsrk').read_text().expandtabs(2)
    assert source.count(table)==1
    source='from "table.lsrk" import base_map_bytes\n'+source.replace(table,'')
    (work/'expressions.lsrk').write_text(source)
    # Use the lead's declaration equality checks before replacing the
    # assembler and row codec's private records with Plan imports.
    sys.path.insert(0,str(root.parent/'oracle'))
    try:
        from shared import stage_bindings,stage_admission
    finally:
        sys.path.pop(0)
    plan=('records','builder','rows','tables')
    for name in plan:
        src=root.parent/'vendor/plan/shared'/(name+'.lsrk')
        shutil.copyfile(src,work/src.name)
    stage_bindings(root.parent,work)
    stage_admission(work)
    shutil.copyfile(root/'visits.lsrk',work/'visits.lsrk')
    return {name+'.lsrk':digest(work/(name+'.lsrk')) for name in
            shared+types+plan+('bindings','document','visits','expressions','types','table')}

def test_visits(root,work,laser,run,wasm):
    code=(work/'visits.lsrk').read_text()+(root/'oracle/visits_test.lsrk').read_text()
    (work/'visit_tests.lsrk').write_text(code)
    log=run('visit_tests',laser,'test','visit_tests.lsrk')
    print(log[-240:],flush=True)
    names=re.findall(r'^pub fn (test_cl_expressions_\w+)\(',code,re.M)
    assert names and f'{len(names)}/{len(names)} passed' in log
    commands=['laser test visit_tests.lsrk']
    if not wasm: return len(names),commands
    (work/'visit_suite.lsrk').write_text(code.replace('pub fn test_cl_expressions_', '@export_abi\npub fn test_cl_expressions_'))
    build=['build','visit_suite.lsrk','--release','--lean','--target=wasm32',
        *[arg for n in names for arg in ('--wasm-export','laser_'+n)]]
    run('visit_wasm',laser,*build)
    print(run('visit_wasm_test','node',root/'oracle/wasm.js',str(len(names)),'visit_suite.wasm'),flush=True)
    commands.extend(['laser '+' '.join(build),f'node oracle/wasm.js {len(names)} visit_suite.wasm'])
    return len(names),commands

def fault_cases(root,directory):
    # As in the lead's service_faults.py, substitute a failed push or
    # reply in a disposable dependency. No original fixture uses these
    # generations. The active consumer is always the exact kmutate copy.
    path=directory/'occurrences.lsrk'
    s=path.read_text()
    for old,new in [
        ('if not rows.push(row):','if generation==990 or not rows.push(row):'),
        ('if id>=rows.len:', 'if id>=rows.len or (generation==991 and rows.at(id).inference!=0):'),
        ('while memo.head!=4294967295:', 'if memo.generation==992: return false\n  if memo.generation==993: return true\n  while memo.head!=4294967295:'),
    ]:
        assert s.count(old)==1,old
        s=s.replace(old,new)
    path.write_text(s)
    (directory/'visits_test.lsrk').write_text((root/'oracle/visits_test.lsrk').read_text()+
                                                (root/'oracle/visits_faults.lsrk').read_text())

def mutations(root,work,graph):
    # Compiler update 6 permits carry-forward only with unchanged K and
    # vectors. Keep the original command, counts and compiler identifiable.
    prior=json.loads((root/'oracle/prior-mutations.json').read_text())
    for name,sha in prior['files'].items():
        assert digest(root/name)==sha,('new mutation sample needed',name)
    private=set(p.name for p in root.glob('*.lsrk'))-{'visits.lsrk'}
    results=prior['results']
    assert set(results)==private|{p+'_default' for p in private}
    print('Retained',len(private),'unchanged samples from',prior['commit'],prior['compiler'],flush=True)
    directory=work/'visits'
    directory.mkdir(exist_ok=True)
    for name in graph: shutil.copyfile(work/name,directory/name)
    fault_cases(root,directory)
    # Build the edited consumer in the production release profile.
    # Reuse compiled dependencies. Execute every test through its
    # generated ABI, checking the status separately from the answer.
    tests=directory/'visits_test.lsrk'
    text=tests.read_text()
    names=re.findall(r'^pub fn (test_cl_expressions_\w+)\(',text,re.M)
    tests.write_text(text.replace('pub fn test_cl_expressions_', '@export_abi\npub fn test_cl_expressions_'))
    assert names and len(names)==len(set(names))
    runner=['#include "abi/trial.h"', 'int main(void) {', '    bool ok;']
    for name in names:
        runner.extend(['    ok = false;',f'    if (laser_{name}(&ok) || !ok) return 1;'])
    (directory/'trial_main.c').write_text('\n'.join(runner+['    return 0;', '}', '']))
    replay=('if [ -n "${K_SHELL_ENV:-}" ]; then . "$K_SHELL_ENV"; fi; '
            'cat visits.lsrk visits_test.lsrk > trial.lsrk && '
            '"$LASER" build trial.lsrk --release --lean --static-lib libtrial.a --emit-abi abi && '
            'cc trial_main.c libtrial.a -lm -o replay && ./replay')
    for suffix,flags in [('', ['--max','4','--seed','1243']),('_default',[])]:
        key='visits.lsrk'+suffix
        dest=work/(key+'.tsv')
        dest.unlink(missing_ok=True)
        released=os.environ.get('CL_EXPRESSIONS_RELEASED')
        jobs='4' if released and Path(released).is_file() else '2'
        cmd=['kmutate','visits.lsrk','--root','.','--run',replay,'--jobs',jobs,*flags,'--out','../'+dest.name]
        proc=subprocess.run(cmd,cwd=directory)
        if not dest.is_file(): raise RuntimeError(f'kmutate did not produce {dest.name}, exit {proc.returncode}')
        with dest.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==(40 if suffix else 4) and all(r['result'] in ('SURVIVED','refused') for r in rows)
        pending=[r for r in rows if r['result']=='SURVIVED']
        assert proc.returncode==int(bool(pending))
        with (root/'mutation-survivors.tsv').open() as f: known=list(csv.DictReader(f,delimiter='\t'))
        identity=lambda row:tuple(row[x] for x in ['file','line','was','became'])
        assert {identity(r) for r in pending}=={identity(r) for r in known if r['file']=='visits.lsrk' and r.get('seed','1')==('1' if suffix else '1243') and r['reason'].strip()},pending
        results[key]=dict(service_faults=['push refused','lookup missing','clear refused','clear incomplete'],sampled=len(rows),refused=len(rows)-len(pending),command=shlex.join(cmd))
    return results
