"""Assemble the production sources and select the transitive replay for one module."""
import json, os, re, subprocess, sys, tempfile
from pathlib import Path

modules = ['platform','vendor/base/roots','clock','view','post','input','lifecycle','events','boundary','worker','coordination','deferred','handlers','queue','windows','publication','crossing','moves','contacts','planning','activity','storage','session','packets','returns','notices','releases','world','surfaces','history','shutdown','retries','inbox','descriptor','rectangles','targets']
vectors = [Path('oracle/vectors.txt'),Path('oracle/state-vectors.txt')]

def without_schema(text):
    return re.sub(r'(?m)^from "schema.lsrk" import .+\n','',text)

def assemble(work,replay=False):
    for name in ['fields.lsrk','number.lsrk']:
        (work/name).write_bytes((Path('vendor/base')/name).read_bytes())
    (work/'schema.lsrk').write_bytes(Path('schema.lsrk').read_bytes())
    files = [Path(m+'.lsrk') for m in modules]
    if replay:
        files.extend([*vectors, Path('oracle/requests.lsrk'),Path('oracle/loans.lsrk')])
    path = work / ('replay.lsrk' if replay else 'shell.lsrk')
    joined='\n'.join(f.read_text() for f in files)
    imports=sorted(set(re.findall(r'(?m)^from "schema.lsrk" import (.+)$',joined)))
    joined=without_schema(joined)
    shared=sorted({name.strip() for group in imports for name in group.split(',')})
    joined='from "schema.lsrk" import '+', '.join(shared)+'\n'+joined
    names=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',joined)
    assert len(names)==len(set(names)), 'duplicate declaration'
    path.write_text(joined)
    return path

def selected(program,module):
    # Scope fault runs to the module's own replay groups. The baseline
    # always runs every test, including the wasm replay.
    if module not in ('platform','notices','descriptor'):
        program=program.splitlines()[0]+'\n'+program[program.index('// rust-lang/libm 0.2.16 hypot.rs'):]
    groups = dict(targets='targets',rectangles='rectangles',descriptor='descriptor',inbox='inbox',retries='retries',shutdown='shutdown',history='motion_reply',surfaces='surfaces',world='world',releases='releases',notices='notices',returns='returns',packets='packets',session='session',activity='activity host_calls',storage='storage contacts_state move_rows',worker='worker',coordination='coordination',deferred='deferred latch',handlers='created report',queue='settled',publication='writer offer exchange',planning='planning',contacts='contacts tokens capacity',platform='message diagnostic thermal backoff',moves='links pointer_cases tail',windows='windows stage handoff',crossing='deadlines exchange frame',clock='clock requests', view='view view_loans density', post='post post_misuse haptic inbox_io post_growth',
        input='distance pad input_limits input_private pad_exact_loan', lifecycle='focus lifecycle lifecycle_private seed_loss history history_limits',
        events='events motion_requests moments', boundary='boundary routes registration extents motion_requests')
    wanted = set(groups[module].split())
    # Compile only the transitive callees of these replay groups for
    # each mutation. Keep definitions byte-identical and in source order.
    decl = re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)\(.*\n(?:\t.*\n|\n)*')
    bodies = {m[1]:m[0] for m in decl.finditer(program)}
    needed = {'test_ash_'+name for name in wanted}
    assert needed <= bodies.keys(), needed-bodies.keys()
    todo = list(needed)
    while todo:
        for name in re.findall(r'\b(\w+)\b',bodies[todo.pop()]):
            if name in bodies and name not in needed:
                needed.add(name)
                todo.append(name)
    trimmed=decl.sub(lambda m: m[0] if m[1] in needed else '',program)
    header,body=trimmed.split('\n',1)
    names=[n for n in header.split(' import ')[1].split(', ') if re.search(r'\b'+n+r'\b',body)]
    return ('from "schema.lsrk" import '+', '.join(names)+'\n' if names else '')+body

def report(data,program):
    assert data['test_report_version']==2 and data['entry_errors']==0, data
    entry,=data['entries']
    assert Path(entry['path']).resolve()==program.resolve() and entry['status']=='complete',entry
    assert len(entry['tests'])==data['passed']+data['failed']>0
    assert all(t['status'] in ('passed','failed') for t in entry['tests'])
    assert {t['name'] for t in entry['tests']}==set(re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(',program.read_text()))
    return data

def wasm_test(program,work):
    # Keep emit/link failures separate from a negative vector comparison.
    wasm=work/'test.wasm'
    command=[os.environ['LASER'],'build',program,'--target=wasm32','--lean','--dev','-o',wasm,'--json']
    result=subprocess.run(command,capture_output=True,text=True)
    if result.returncode:
        raise RuntimeError(result.stdout+result.stderr)
    assert json.loads(result.stdout)['ok']
    return subprocess.run(['node','oracle/wasm.js',wasm,program],capture_output=True,text=True)

def main(stage,module):
    with tempfile.TemporaryDirectory() as target:
        work=Path(target)
        program=assemble(work,True)
        program.write_text(selected(program.read_text(),module))
        result=wasm_test(program,work)
        if result.returncode:
            sys.exit(result.stderr or result.stdout)
        if stage=='fast':
            return
        assert stage=='replay'
        env=os.environ.copy()
        if sys.platform=='darwin':
            env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        raw=subprocess.check_output([env['LASER'],'test',program,'--json'],env=env,text=True)
        data=report(json.loads(raw),program)
        assert data['ok'] and data['failed']==0 and len(data['arms'])==3
        assert data['passed']==int(result.stdout)

if __name__=='__main__':
    main(*sys.argv[1:])
