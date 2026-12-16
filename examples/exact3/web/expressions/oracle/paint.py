"""Replay original dataset::lower outputs and its ordered plan effects."""
from pathlib import Path
from vectors import items,lit
import json,os,subprocess

def replay(dest,stage):
    code=(dest/'webjoined.lsrk').read_text()
    original=Path('oracle/paint.tsv').read_text().splitlines()
    triples=[bytes.fromhex(line.split('\t')[2]) for line in original if line.startswith('paint\t')]
    rows=iter(original+Path('oracle/program.tsv').read_text().splitlines())
    tests=[]
    for i,row in enumerate(rows):
        op,count,raw,status,answer=row.split('\t')
        assert op in ('paint','program')
        fields=triples[i%len(triples)]
        parsed=bytes(len(list(items(fields)))//3)
        want=bytes.fromhex(answer)
        body=[f'pub fn test_web_paint_{i}() -> bool:',
              '  facets fuel',
              '  var rules: FixedArray[u8,8192]=fixed_new()',
              '  var marks: FixedArray[u32,32]=fixed_new()',
              '  var meta: FixedArray[u32,4]=fixed_new()',
              '  var dst: FixedArray[u8,512]=fixed_new()',
              f'  let n=web_dataset_collect(fields: {lit(fields)}, parsed: {lit(parsed)}, edit rules: rules.as_mut_slice(), edit marks: marks.as_mut_slice(), edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice())',
              f'  if meta[2]!={count}: return false']
        if op=='program':
            data=bytes.fromhex(raw)
            first=next(items(data))
            program=bytes.fromhex(first.decode())
            facts=data[len(first)+4:]
            body[-2:-1]=['  var tmp: FixedArray[u8,1024]=fixed_new()',
                         '  var packed: FixedArray[u8,1024]=fixed_new()',
                         f'  let n=web_dataset_program(code: {lit(program)}, facts: {lit(facts)}, frames: b"", flags: 0, shift: 0, parsed: {lit(parsed)}, edit scratch: tmp.as_mut_slice(), edit fields: packed.as_mut_slice(), edit rules: rules.as_mut_slice(), edit marks: marks.as_mut_slice(), edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice())']
        if status=='1':
            if want.startswith(b'invalid '):
                body+=['  if n!=-10: return false',
                       '  let size=web_edits_invalid(part: meta[3], edit dst: dst.as_mut_slice())']
            else:
                body+=['  if n!=-5 and n!=-8: return false',
                       f'  let input: Slice[u8]={lit(fields)}',
                       f'  let arg=web_expressions_span(data: input, index: meta[1]*3)',
                       f'  let size=web_dataset_error(native: false, reason: n, name: input.tail(arg.start).take(arg.count), edit dst: dst.as_mut_slice())']
        else:
            body+=['  let size=n']
        body+=[f'  if size!={len(want)} or not dst.as_slice().eq_at(0,{lit(want)}): return false']
        for j in range(int(count)):
            kind,_,_,err,text=next(rows).split('\t')
            assert kind=='rule' and err=='0'
            css=bytes.fromhex(text)
            body+=[f'  if marks[{j*2+1}]!={len(css)} or not rules.as_slice().eq_at(marks[{j*2}],{lit(css)}): return false']
        tests.append('\n'.join(body+['  return true']))
    assert len(tests)==2*len(triples)
    path=dest/'paint_tests.lsrk'
    path.write_text(code+'\n'+'\n\n'.join(tests)+'\n')
    cmd=[os.environ['LASER'],'test',path,'--native-timeout-ms','3600000','--json']
    stage['commands'].append('$LASER test $TMPDIR/webjoin/paint_tests.lsrk --native-timeout-ms 3600000 --json')
    run=subprocess.run(cmd,text=True,capture_output=True)
    (dest/'paint.log').write_text(run.stdout+run.stderr)
    result=json.loads(run.stdout)
    entry,=result['entries']
    assert entry['path']==str(path) and entry['status']=='complete' and result['failed']==0
    stage['paint']={k:v for k,v in result.items() if k not in ['entries','imported_tests']}
    print('paint',str(result)[:600],flush=True)
    passed={t['name'] for t in entry['tests'] if t['status']=='passed'}
    paint={f'test_web_paint_{i}' for i in range(len(tests))}
    assert result['ok'] and run.returncode==0 and paint<=passed and len(passed)==result['passed']
    stage['paint'].update(cases=len(paint),peer_tests=sorted(passed-paint))
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
