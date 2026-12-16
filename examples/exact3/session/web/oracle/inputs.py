import json
from pathlib import Path
from replay import literal,build_cases,lookup_cases,carrier_cases,undo_cases,transition_cases,session_cases,command_cases,adopt_cases,receive_cases,restart_cases,shift_cases,restore_cases

def replay(vectors):
    rows=[json.loads(line) for line in vectors.splitlines()]
    lines=['pub fn test_sw_receipt() -> bool:', '\tfacets no_gc, fuel','\tvar dst: FixedArray[u8,96]=fixed_new()']
    receipts=[r[1:] if r[0]=='adapter_key' else r for r in rows]
    for v,res in (r for r in receipts if len(r)==2 and isinstance(r[1],dict) and set(r[1]) in ({"Ok"},{"Err"})):
        s=v if isinstance(v,str) else ''
        answer=next(iter(res.values()))
        n=len(answer) if 'Ok' in res else -len(answer)
        lines.append(f'\tif sw_receipt(value: {literal(s)}, edit dst: dst.as_mut_slice()) != {n}: return false')
        lines.append(f'\tif not dst.as_slice().eq_at(0,{literal(answer)}): return false')
    return '\n'.join(lines+['\treturn true',''])+build_cases(rows)+lookup_cases(rows)+carrier_cases(rows)+undo_cases(rows)+transition_cases()+session_cases(rows)+command_cases(rows)+adopt_cases()+receive_cases(rows)+restart_cases(rows)+shift_cases(rows)+restore_cases(rows)

def extra_tests():
    files=[Path('oracle/capacity.lsrk'),Path('oracle/invariants.lsrk'),Path('repro/lib.lsrk'),Path('repro/undo.lsrk')]
    return '\n'.join(p.read_text() for p in files)

def port_tests():
    files=['oracle/change.lsrk','oracle/payload.lsrk','repro/complex.lsrk','oracle/overlay_paths.lsrk','repro/browser.lsrk']
    return '\n'.join(Path(f).read_text() for f in files)

def complete(result,path):
    data=json.loads(result.stdout)
    assert data['test_report_version']==2 and data['entry_errors']==0,data
    entry,=data['entries']
    assert entry['status']=='complete' and Path(entry['path']).resolve()==path.resolve(),entry
    statuses=[t['status'] for t in entry['tests']]
    assert statuses and not entry['imported_tests'] and not data['fuel_exhausted'],data
    assert statuses.count('passed')==data['passed'] and statuses.count('failed')==data['failed'],data
    assert data['passed']+data['failed']==len(statuses),data
    assert data['ok']==(result.returncode==0)==(data['failed']==0),data
    entry['path']=path.name
    return data
