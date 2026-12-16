"""Drive the shared operations only as far as captured completions allow."""
import json
import shutil
from pathlib import Path


def reports(work, rows):
    shared = Path('../shared')
    shutil.copy(shared/'shared.lsrk',work)
    src = ['from "shared.lsrk" import CliCompileError']
    for file in ['compile_call','diagnostics']:
        text = (shared/(file+'.lsrk')).read_text()
        assert text.splitlines()[0] == src[0]
        # The test-only join keeps arena borrowers module-private. Only
        # the zero-argument tests cross the Wasm boundary.
        src.append(text.split('\n',1)[1].replace('pub fn cli_', 'fn cli_'))
    for i,r in enumerate(rows):
        op = r['op']
        a = r['answer']
        if op not in ['compile','compile_warned','compile_path','compile_path_source_all',
                      'check_path','check_path_source','machine_pass']:
            continue
        diagnostics = a.get('before',a).get('diagnostics',[]) if not op.startswith('compile') else a.get('errors',[]) + a.get('warnings',[])
        if op not in ('compile','compile_path','compile_path_source_all') and not diagnostics:
            continue
        src.append(f'pub fn test_cli_vnext_cases_report_{i}() -> bool:')
        def emit(line):
            src.append('\t'+line)
        # The first two completions are the actual parse or read observation,
        # not an inference about where a downstream refusal took place.
        if op in ('compile','compile_path','compile_path_source_all'):
            kind,stage = {'compile':(0,12), 'compile_path':(1,10),
                          'compile_path_source_all':(4,11)}[op]
            path = 4294967295 if kind==0 else i
            source = 4294967295 if kind==1 else i
            emit(f'var turn=cli_compile_begin(kind: {kind},path: {path},source: {source},mapped: false)')
            emit(f'if turn.stage!={stage}: return false')
            if kind==4:
                errors = len(a.get('errors',[]))
                emit(f'if not cli_compile_resume(edit turn:,stage: 11,value: {i},map: 4294967295,errors: {errors}): return false')
                emit(f'if turn.stage!={int(errors>0)} or turn.errors!={errors}: return false')
            elif kind==1 or 'parse_ok' in a:
                failed = kind==0 and not a['parse_ok']
                emit(f'if not cli_compile_resume(edit turn:,stage: {stage},value: {i},map: 4294967295,errors: {int(failed)}): return false')
                emit(f'if turn.stage!={1 if failed else stage+1}: return false')
        if not diagnostics:
            emit('return true')
            continue
        # Intern the borrowed fields for this call only. A null file is
        # the sole absent ID. No body parses diagnostic message prose.
        ids = {}
        def ref(value):
            key = json.dumps(value,sort_keys=True)
            return ids.setdefault(key,len(ids)+1)
        emit('var rows: Arena[CliCompileError]=arena_new(0)')
        emit(f'let batch=cli_diagnostics(rows: rows,limit: {len(diagnostics)})')
        emit('var dst: FixedArray[u32, 6]=fixed_new()')
        for j,d in enumerate(diagnostics):
            fields = [ref(d['severity']),ref(d['id']),ref(d['message']),
                      ref([d['line'],d['col'],d['end_col']]),
                      ref(d['file']) if d.get('file') else 4294967295,ref(d.get('related',[]))]
            args = ','.join(f'{key}: {value}' for key,value in zip(
                ['phase','id','message','span','file','related'],fields))
            emit(f'let row{j}=cli_diagnostic({args})')
            emit(f'if not cli_diagnostic_push(edit rows:,batch:,row: row{j}): return false')
        emit(f'if rows.len!={len(diagnostics)}: return false')
        for j in range(len(diagnostics)):
            emit(f'if not cli_diagnostic_write(rows:,batch:,index: {j},edit dst: dst.as_mut_slice()): return false')
            for k,key in enumerate(['pass','id','message','span','file','related']):
                emit(f'if dst[{k}]!=row{j}.{key}: return false')
        emit('return true')
    (work/'reports.lsrk').write_text('\n'.join(src)+'\n')
