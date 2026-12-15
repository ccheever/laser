"""Record a reproducible sample of single-fault Wasm runs under the lane pin."""
import os,sys
import subprocess
from pathlib import Path

os.environ['VOCAB_ORIGINAL']=str(Path.cwd())
work=Path(os.environ['CARGO_TARGET_DIR'])/'vocabulary/mutations'
os.environ['VOCAB_MUTATIONS']=str(work)
work.mkdir(parents=True,exist_ok=True)
command='python3 -B oracle/mutant.py'
if os.environ.get('LANE_ROOT'):
    command='. "$LANE_ROOT/lane-env.sh" && '+command
for name in Path('sources.txt').read_text().splitlines()+['motion.lsrk']:
    if name.startswith('vendor/') or (len(sys.argv)>1 and name not in sys.argv[1:]): continue
    result=subprocess.run(['kmutate',name,'--root','.','--max',os.environ.get('VOCAB_MUTATIONS_PER_FILE','4'),'--timeout','1500','--seed','1',
                           '--out',work/(name+'.tsv'),'--run',command])
    if not (work/(name+'.tsv')).exists(): raise SystemExit(result.returncode or 1)
    for row in (work/(name+'.tsv')).read_text().splitlines()[1:]:
        file,line,_,old,new,status,*_=row.split('\t')
        if status=='refused': continue
        explanation=f'{file}\t{line}\t{old} to {new}\t'
        assert status=='SURVIVED' and explanation in Path('mutation-survivors.tsv').read_text(),row
