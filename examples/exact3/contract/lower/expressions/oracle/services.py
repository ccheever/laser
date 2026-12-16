"""Assemble the lead's published modules without duplicating the base table."""
import hashlib,re,shutil,sys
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
