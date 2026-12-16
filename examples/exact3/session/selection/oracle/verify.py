"""Verify and count the saved stock inputs before taking rung two."""
import csv,hashlib,json
from pathlib import Path
from state_render import state


def reference(work):
    counts={}
    for name in ('state','history'):
        expected=Path('oracle',name+'.jsonl').read_bytes()
        assert (work/(name+'.jsonl')).read_bytes()==expected,name
        counts[name]={'cases':len(expected.splitlines()),'sha256':hashlib.sha256(expected).hexdigest()}
    for name,text in state(map(json.loads,Path('oracle/state.jsonl').read_text().splitlines())).items():
        assert text==Path('oracle',name+'_vectors.lsrk').read_text(),name
    return counts


def sweeps():
    result={}
    reasons=list(csv.DictReader(Path('mutation-survivors.tsv').read_text().splitlines(),delimiter='\t'))
    for module in ('history','scene','board','style','reply','mount'):
        saved=Path('oracle',module+'.tsv')
        rows=list(csv.DictReader(saved.read_text().splitlines(),delimiter='\t'))
        assert rows
        for row in rows:
            assert row['file']==module+'.lsrk'
            assert row['source'].strip()==Path(row['file']).read_text().splitlines()[int(row['line'])-1].strip()
            if row['result']!='refused':
                assert row['result']=='SURVIVED' and any(
                    reason['file']==row['file'] and reason['line']==row['line'] and
                    reason['change']==row['was']+' to '+row['became'] for reason in reasons),row
        result[module]=dict(seeded=len(rows),refused=sum(r['result']=='refused' for r in rows),
            command=f"kmutate {module}.lsrk --root . --run 'python3 -B oracle/sweep.py {module}'")
    return result
