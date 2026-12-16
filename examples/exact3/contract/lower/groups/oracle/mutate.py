from pathlib import Path
import sys,os,subprocess,csv
src=Path(__file__).resolve().parents[1]
work=Path(os.environ['CARGO_TARGET_DIR'])/'lower_groups'/'samples'
work.mkdir(exist_ok=True,parents=True)
os.environ.update(TMPDIR=str(work),CG_LEAD=str(src.parent))
cmd='if [ -n "$GROUP_SHELL_ENV" ]; then . "$GROUP_SHELL_ENV"; fi; python3 -B oracle/sample.py'
for file in sys.argv[1:] or (src/'sources.txt').read_text().splitlines():
    if "/" in file:continue
    os.environ["CG_MUTANT"]=file
    output=work/(file+'.tsv')
    output.unlink(missing_ok=True)
    p=subprocess.run(['kmutate',file,'--root','.', '--seed','371','--max','2','--out',str(output),'--run',cmd],cwd=src,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    print(file,p.returncode,p.stdout[-500:],flush=True)
    if not output.exists():sys.exit('No report')
    print(output.read_text(),flush=True)
    rows=list(csv.DictReader(output.open(),delimiter="\t"))
    if len(rows)!=2 or any(r['result'] not in ('refused','SURVIVED') for r in rows):
        sys.exit("Invalid mutation report")
    with (src/'mutation-survivors.tsv').open() as f:
        known={(r['file'],r['line'],r['was'],r['became']) for r in csv.DictReader(f,delimiter='\t')}
    for r in rows:
        if r['result']=='SURVIVED' and (r['file'],r['line'],r['was'],r['became']) not in known:
            sys.exit('Unexpected survivor: '+str(r))
