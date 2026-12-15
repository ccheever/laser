"""Replay original dataset::lower outputs and its ordered plan effects."""
from pathlib import Path
from vectors import items,lit
import json,os,subprocess

def replay(dest,stage):
    code=(dest/'webjoined.lsrk').read_text()
    rows=iter(Path('oracle/paint.tsv').read_text().splitlines())
    tests=[]
    for i,row in enumerate(rows):
        op,count,raw,status,answer=row.split('\t')
        assert op=='paint'
        fields=bytes.fromhex(raw)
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
    path=dest/'paint_tests.lsrk'
    path.write_text(code+'\n'+'\n\n'.join(tests)+'\n')
    cmd=[os.environ['LASER'],'test',path,'--json']
    stage['commands'].append('$LASER test $TMPDIR/webjoin/paint_tests.lsrk --json')
    run=subprocess.run(cmd,text=True,capture_output=True)
    (dest/'paint.log').write_text(run.stdout+run.stderr)
    result=json.loads(run.stdout)
    stage['paint']=result
    print('paint',str(result)[:600],flush=True)
    assert result['ok'] and result['passed']==len(tests) and run.returncode==0
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
