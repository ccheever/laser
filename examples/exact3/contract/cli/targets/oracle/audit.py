import os
from pathlib import Path
import shutil
import subprocess
import json
from join import join
from driver import tests, work, here, oracle, run, c

root = work/'audit'
root.mkdir(exist_ok=True)
source = join(here,root)
prefix = source[:source.index((here/'module_targets.lsrk').read_text().expandtabs(2))]
(root/'prefix').write_text(prefix)
(root/'tests').write_text(tests()[0])
for f in [*(here/f for f in (here/'ORDER').read_text().split()), here/'ORDER',oracle/'mutate.py',oracle/'wasm.js']:
    shutil.copyfile(f,root/f.name)
command = 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; exec python3 mutate.py'
for name in (root/'ORDER').read_text().split():
    table=work/(name+'.tsv')
    args=['kmutate',name,'--root','.','--run',command,'--max','4','--seed','1',
          '--timeout','240','--jobs','2','--out',table]
    print('checking',name,flush=True)
    result=subprocess.run(args,cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(result.stdout[-750:],flush=True)
    if not table.exists(): raise SystemExit(result.returncode or 1)
