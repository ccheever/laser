from pathlib import Path
import os,sys,json
work=Path(os.environ['TMPDIR'])
os.chdir('..')
sys.path.insert(0,str(Path('oracle').resolve()))
import join
log={}
join.build(['embed','events','controls','hooks'],work,log)
(work/'combined.json').write_text(json.dumps(log,indent=2))
