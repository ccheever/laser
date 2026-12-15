from pathlib import Path
import hashlib
import csv
import re
from adapter.receipt import integration

oracle=Path(__file__).resolve().parent


def finish(result,output,integrated):
    r=result['rungs']['2']
    r['vectors']={p:len((oracle/(p+'.txt')).read_text().splitlines())
                  for p in ['order','world','outside','fold']}
    r['arms']=['native -O3','ASan/UBSan forced checks','Pilot','wasm32']
    r['replay_sha256']=hashlib.sha256((output/'tests.lsrk').read_bytes()).hexdigest()
    changes=list(csv.DictReader((oracle/'faults.tsv').open(),delimiter='\t'))
    refused=[]
    for i,change in enumerate(changes):
        log=(output/f'mutant{i}.log').read_text()
        failures=re.findall(r'FAIL (test_gc_frames_\w+):',log)
        assert failures,log[-800:]
        refused.append(dict(file=change['file'],line=int(change['line']),witness=failures[0]))
    r['mutations_refused']=len(refused)
    r['witnesses']=refused
    r['commands']+=['python3 -B oracle/mutate.py','laser test mutant<N>.lsrk for each row in oracle/faults.tsv']
    result['rungs']['3']=integration(integrated)
    return result
