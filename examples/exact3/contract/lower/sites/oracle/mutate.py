"""Run each seeded edit in a fresh copy, with the same joined dependencies."""
import os, subprocess, sys
from pathlib import Path
src=Path(__file__).resolve().parent.parent
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'sites'
os.environ['TMPDIR']=str(work)
os.environ['SITES_PREFIX']=str(work/'prefix.lsrk')
os.environ['SITES_REPLAY']=str(work/'replay.lsrk')
sys.path.insert(0,str(src.parent/'oracle'))
from join import library
prefix=library()+'\n'
(work/'prefix.lsrk').write_text(prefix)
parts=(src/'sources.txt').read_text().splitlines()
joined=prefix+'\n'.join((src/p).read_text() for p in parts)
suite=(work/'parity.lsrk').read_text()
assert suite.startswith(joined)
(work/'replay.lsrk').write_text(suite[len(joined):])
command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat "$SITES_PREFIX" '+' '.join(parts)+' "$SITES_REPLAY" > trial.lsrk && "$LASER" test trial.lsrk'
for part in sys.argv[1:] or parts:
    log=work/(part+'.mutations')
    with log.open('w') as f:
        p=subprocess.run(['kmutate',part,'--root','.','--run',command,'--max','8','--seed','1243',
                          '--out',str(work/(part+'.tsv'))],cwd=src,stdout=f,stderr=subprocess.STDOUT)
    print(part,p.returncode,log.read_text()[-2000:],flush=True)
