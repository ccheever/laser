from pathlib import Path
import hashlib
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
        refused.append(dict(file=change['file'],line=int(change['line']),witness=failures[0]))
    assert refused
    return refused


def finish(result,output,integrated):
    r=result['rungs']['2']
    r['vectors']={p:len((oracle/(p+'.txt')).read_text().splitlines())
                  for p in ['order','world','outside','fold','keys','turns','headless','edits']}
    samples,valid,refused=map(int,(output/'generated.log').read_text().split())
    assert samples>=1_000_000 and valid and refused and valid+refused==samples
    r['key_inputs']=dict(per_entry=samples,valid_utf8=valid,invalid_utf8=refused)
    r['arms']=['native -O3','ASan/UBSan forced checks','Pilot','wasm32']
    r['replay_sha256']=hashlib.sha256((output/'tests.lsrk').read_bytes()).hexdigest()
    r['extra_sha256']=hashlib.sha256((output/'extra/tests.lsrk').read_bytes()).hexdigest()
    refused=witnesses(output,'faults.tsv')+witnesses(output/'extra','extra.tsv')
    r['mutations_refused']=len(refused)
    r['witnesses']=refused
    r['commands']+=['(cd extra && python3 -B oracle/mutate.py extra)','python3 -B oracle/mutate.py',
                    'laser test mutant<N>.lsrk for each row in oracle/faults.tsv and oracle/extra.tsv']
    result['rungs']['3']=integration(integrated)
    return result
