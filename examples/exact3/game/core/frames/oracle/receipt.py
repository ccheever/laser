from pathlib import Path
import hashlib
import owned
import csv
import re
from adapter.receipt import integration

oracle=Path(__file__).resolve().parent


def witnesses(folder,manifest):
    changes=list(csv.DictReader((oracle/manifest).open(),delimiter='\t'))
    refused=[]
    for i,change in enumerate(changes):
        log=(folder/f'mutant{i}.log').read_text()
        failures=re.findall(r'FAIL (test_gc_frames_\w+):',log)
        assert failures,log[-800:]
        refused.append(dict(change,line=int(change['line']),witness=failures[0]))
    assert refused
    return refused


def sample_summary(refused):
    """Match the saved kmutate samples to live refusals or equivalence arguments."""
    def key(row):
        return row['file'],int(row['line']),row['was'],row['became']

    live={key(row) for row in refused}
    ledger=list(csv.DictReader((oracle.parent/'mutation-survivors.tsv').open(),delimiter='\t'))
    ledger=[row for row in ledger if not any((oracle/group/row['file']).exists() for group in ('session','banks'))]
    equivalent={key(row) for row in ledger if row['reason'].strip()}
    assert len(equivalent)==len(ledger) and live.isdisjoint(equivalent)
    summaries=[]
    explained=set()
    root=oracle/'mutations'
    for directory in (root,root/'seed13'):
        summary={}
        for name in (oracle.parent/'join').read_text().splitlines():
            if Path(name).stem in owned.subjects: continue
            # The first sample predates the retained-row implementation.
            if directory==root and name=='warm.lsrk': continue
            path=directory/Path(name).with_suffix('.tsv')
            rows=list(csv.DictReader(path.open(),delimiter='\t'))
            assert rows and all(row['file']==name and row['result'] in ('refused','SURVIVED') for row in rows)
            survivors=[key(row) for row in rows if row['result']=='SURVIVED']
            assert set(survivors)<=live|equivalent,set(survivors)-live-equivalent
            explained.update(set(survivors)&equivalent)
            summary[name]=dict(sampled=len(rows),initially_refused=len(rows)-len(survivors),
                               refused_on_replay=sum(k in live for k in survivors),
                               equivalent=sum(k in equivalent for k in survivors))
        summaries.append(summary)
    assert explained=={k for k in equivalent if Path(k[0]).stem not in owned.subjects}
    return summaries


def finish(result,output,integrated):
    r=result['rungs']['2']
    r['vectors']={p:len((oracle/(p+'.txt')).read_text().splitlines())
                  for p in ['order','world','outside','fold','keys','turns','headless','edits','warm']}
    samples,valid,refused=map(int,(output/'generated.log').read_text().split())
    assert samples>=1_000_000 and valid and refused and valid+refused==samples
    r['key_inputs']=dict(per_entry=samples,valid_utf8=valid,invalid_utf8=refused)
    r['arms']=['native -O3','ASan/UBSan forced checks','Pilot','wasm32']
    inputs,equal,short=map(int,(output/'owners.log').read_text().split())
    assert inputs>=1_000_000 and 0<equal<inputs and 0<short<=inputs
    r['owner_inputs']=dict(per_entry=inputs,equal=equal,short_pool_refusals=short)
    r['replay_sha256']=hashlib.sha256((output/'tests.lsrk').read_bytes()).hexdigest()
    r['extra_sha256']=hashlib.sha256((output/'extra/tests.lsrk').read_bytes()).hexdigest()
    r['warm_sha256']=hashlib.sha256((output/'warm/tests.lsrk').read_bytes()).hexdigest()
    refused=witnesses(output,'faults.tsv')+witnesses(output/'extra','extra.tsv')+witnesses(output/'warm','warm.tsv')
    r['mutations_refused']=len(refused)
    r['witnesses']=refused
    r['saved_kmutate_samples'],r['seed13_samples']=sample_summary(refused)
    r['commands']+=['(cd warm && python3 -B oracle/mutate.py warm)','(cd extra && python3 -B oracle/mutate.py extra)','python3 -B oracle/mutate.py',
                    'laser test mutant<N>.lsrk for each row in oracle/faults.tsv, oracle/extra.tsv and oracle/warm.tsv']
    result['rungs']['3']=integration(integrated)
    return result
