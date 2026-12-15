import os
from pathlib import Path
import json
from vectors import literal

def harvest(work,run):
    src=(Path(os.environ['RUST_TREE'])/'web/src/lib.rs').read_text()
    start=src.index('errors.sort_by(')
    end=src.index('            Err(errors)',start)
    body=work/'order.rs'
    body.write_text('{'+src[start:end]+'}')
    os.environ['ORDER_BODY']=str(body)
    run('rustc','--edition=2021','oracle/refusal.rs','-o',work/'refusal')
    return run(work/'refusal')

def tests(stage):
    lines=Path('oracle/refusal.jsonl').read_text().splitlines()
    stage['ordered_findings']=len(lines)
    cases=[Path('oracle/refusal.lsrk').read_text()]
    for i,line in enumerate(lines):
        data,rows,expected=json.loads(line)
        n=max(len(expected),1)
        cases.append(f'''
pub fn test_web_publication_order_{i}() -> bool:
	var r: FixedArray[u32, {n*4}]=fixed_new()
	var a: FixedArray[u32, {n}]=fixed_new()
	var b: FixedArray[u32, {n}]=fixed_new()
''')
        for j,v in enumerate(rows):
            if v: cases.append(f'\tr[{j}]={v}\n')
        cases.append(f'\tif web_publication_order(data: {literal(data)}, rows: r.as_slice().take({len(rows)}), edit order: a.as_mut_slice(), edit scratch: b.as_mut_slice())!={len(expected)}: return false\n')
        for j,v in enumerate(expected):
            cases.append(f'\tif a[{j}]!={v}: return false\n')
        cases.append('\treturn true\n')
    return ''.join(cases)
