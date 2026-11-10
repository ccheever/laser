"""Sample only PIDs started here; parity cells only; no process is killed."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EXT = ROOT.parent/'_src/a0b'
BUILD = ROOT.parent/'_src/a1/build'
REC = HERE/'recorded'

def main():
    rows = [json.loads(l) for l in (HERE.parent/'gateway-bench/recorded/corpus.jsonl').read_text().splitlines()]
    plan = BUILD/'profile-plan.tsv'
    plan.write_text(''.join(f"{r['wire']} {r['plain']} {r['cell']} {r['connection']}\n" for r in rows if r['split'] == 'parity'))
    receipt = {'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),
      'binary_sha256':hashlib.sha256((BUILD/'proto-profile').read_bytes()).hexdigest(),'cells':[]}
    for cell in ['control','dispatch','ready-base','ready1m','ready3m','dictionary-test']:
        output = REC/f'profile-{cell}.txt'
        assert not output.exists(),'Do not overwrite a profile'
        args = [str(BUILD/'proto-profile'),str(EXT),str(plan),cell]
        uptime = subprocess.check_output(['uptime'],text=True).strip()
        p = subprocess.Popen(args,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,env={**os.environ,'TMPDIR':str(BUILD)})
        print(cell,'started PID',p.pid,flush=True)
        subprocess.run(['/usr/bin/sample',str(p.pid),'3','1','-mayDie','-file',str(output)],check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        out,err = p.communicate(timeout=30)
        assert p.returncode == 0,(out,err)
        receipt['cells'].append({'cell':cell,'pid':p.pid,'command':args,'uptime':uptime,'stdout':out})
    (REC/'profile-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')

if __name__ == '__main__':
    main()
