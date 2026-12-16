"""Validate the recorded per-source sweep. Never launch a sweep during check."""
import csv, hashlib, json, os
from collections import Counter
from pathlib import Path


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def inputs():
    # Keep side modules and replay vectors separate from any generated
    # Rust output. The two kmutate commands read only the committed data.
    paths=['../types.lsrk','../history/route_moves.lsrk','../shared/plan_view.lsrk',
           'oracle/limits.py','oracle/wasm.mjs','oracle/mutate.py','oracle/fast.mjs',
           'oracle/sweep.py','oracle/private.lsrk','oracle/vectors.tsv',
           'oracle/options.tsv','oracle/manifests.jsonl','oracle/fixture.jsonl']
    paths+=list(Path('vendor').rglob('*.lsrk'))+list(Path('oracle/cases').glob('*.lsrk'))
    return {str(p):digest(p) for p in sorted(paths,key=str)}


def rows(path):
    with Path(path).open() as f:return list(csv.DictReader(f,delimiter='\t'))


def verify():
    summary=json.loads(Path('mutation-summary.json').read_text())
    assert summary['inputs']==inputs(),'sweep inputs changed'
    assert summary['ledger_sha256']==digest('mutation-sweep.tsv')
    assert summary['reasons_sha256']==digest('mutation-survivors.tsv')
    sources=summary['sources']
    assert set(sources)=={p.name for p in Path('.').glob('*.lsrk')}
    edits=rows('mutation-sweep.tsv')
    reasons={(r['file'],r['line'],r['was'],r['became']) for r in rows('mutation-survivors.tsv')
             if r['seed']=='1' and r['reason'].strip()}
    assert len(edits)==summary['seeded']
    assert Counter(e['final'] for e in edits)==summary['final']
    for name,entry in sources.items():
        assert entry['compiler_pin']==os.environ['K_PIN'] and entry['sha256']==digest(name),name
        lines=Path(name).read_text().splitlines()
        subset=[e for e in edits if e['file']==name]
        assert len(subset)==entry['seeded'] and subset,name
        counts=Counter(e['final'] for e in subset)
        assert counts['refused']>=2 and counts['refused']==entry['refused']
        assert counts['equivalent']==entry.get('equivalent',0)
        for e in subset:
            assert lines[int(e['line'])-1].strip()==e['source'],(name,e)
            if e['final']=='equivalent':
                reasons.remove((name,e['line'],e['was'],e['became']))
            else:
                assert e['final']=='refused'
                assert e['result']=='refused' or (e['recheck'] and set(e['recheck'].split())<={'refused','rejected'})
    assert not reasons,reasons
    return dict(seed=summary['seed'],files=len(sources),verified=summary['seeded'],
                **summary['final'],summary_sha256=digest('mutation-summary.json'))

if __name__=='__main__':print(verify())
