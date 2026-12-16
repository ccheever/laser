"""Exercise update publication independently of command dispatch."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, 'oracle')
import success
from sweep import fragment


def sweep():
    root=Path('release').resolve()
    oracle=root/'oracle'
    result=root/'success-mutations.tsv'
    cache=root/'success-sweep.json'
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        w=Path(tmp)
        for f in Path('vendor/base').glob('*.lsrk'):
            shutil.copy(f,w)
        shutil.copy('shared/cli_transfers.lsrk',w)
        shutil.copy(root/'success.lsrk',w)
        shutil.copy(root/'vendor/client/update.lsrk',w)
        prefix='''from "json.lsrk" import base_quote
from "text.lsrk" import base_validate
from "number.lsrk" import base_digits
from "update.lsrk" import xtc_update_text
'''
        for path,names in [('manual/words','xcli_copy'),('parse/line','xcli_p_set'),
                           ('parse/output','xcli_p_b xcli_p_close'),('catalog/version','xcli_c_quoted'),
                           ('catalog/operations','xcli_ct_bool')]:
            for name in names.split():
                prefix+=fragment(path+'.lsrk',name)
        (w/'prefix').write_text(prefix)
        (w/'vectors').write_text(success.replay(oracle))
        h=hashlib.sha256(os.environ['K_PIN'].encode())
        for p in sorted(w.iterdir())+[oracle/f for f in ('success.py','success.jsonl','success_vectors.lsrk','success_sweep.py','sweep.py')]:
            h.update(p.name.encode()+b'\0'+p.read_bytes())
        if not cache.exists() or json.loads(cache.read_text())['sha256']!=h.hexdigest():
            command=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
                     'head -1 success.lsrk > check.lsrk && cat prefix >> check.lsrk && '
                     'tail -n +2 success.lsrk >> check.lsrk && cat vectors >> check.lsrk && '
                     '"$LASER" test check.lsrk --pilot-fuel 200000000 --json')
            run=subprocess.run(['kmutate','success.lsrk','--root','.','--run',command,
                            '--max','40','--jobs','2','--out',result],cwd=w)
            with result.open() as f:
                rows=list(csv.DictReader(f,delimiter='\t'))
            with (root/'mutation-survivors.tsv').open() as f:
                reasons=list(csv.DictReader(f,delimiter='\t'))
            signature=lambda row:tuple(row[k] for k in ('file','line','was','became'))
            survivors=[signature(row) for row in rows if row['result']=='SURVIVED']
            assert run.returncode==int(bool(survivors))
            assert rows and all(row['result'] in ('refused','SURVIVED') for row in rows)
            assert survivors==[signature(row) for row in reasons if row['file']=='success.lsrk' and row['reason']]
            cache.write_text(json.dumps(dict(sha256=h.hexdigest(),command=command,
                                             compiler=os.environ['K_PIN']),indent=2)+'\n')
    return json.loads(cache.read_text())


if __name__=='__main__':
    print(sweep())
