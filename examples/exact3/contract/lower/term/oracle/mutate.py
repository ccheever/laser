"""Seed kmutate faults into every implementation file and replay the committed vectors."""
from pathlib import Path
from join import src, library, parts
import csv, hashlib, os, sys, subprocess

MAX = 40
JOBS = 3

def mutations(work,selected=(),seed=1254):
    digest = hashlib.sha256(Path(os.environ['LASER']).read_bytes()).hexdigest()
    work = work/str(seed)/digest
    work.mkdir(exist_ok=True,parents=True)
    os.environ.update(TERM_MUTATION_WORK=str(work),TMPDIR=str(work))
    (work/'prefix').write_text(library()[:-len(library(True))])
    # The command builds the copy for wasm32, replays plans.gz, generated.gz
    # and limits.txt (Rust's committed answers), then runs private.lsrk.
    cmd='python3 -B oracle/fault.py'
    allowed = [line.split('\t')[:4] for line in (src/'mutation-survivors.tsv').read_text().splitlines()[1:]]
    summary = {}
    unexplained = []
    for file in selected or parts:
        path=work/(file+'.tsv')
        path.unlink(missing_ok=True)
        result=subprocess.run(['kmutate',file,'--root','.','--run',cmd,'--max',str(MAX),'--jobs',str(JOBS),
                               '--seed',str(seed),'--timeout','900','--out',path],
                              cwd=src,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/(file+'.log')).write_text(result.stdout)
        print(result.stdout.strip().splitlines()[-1] if result.stdout.strip() else file,flush=True)
        with path.open() as f:
            rows = list(csv.DictReader(f,delimiter='\t'))
        assert rows, f'kmutate seeded nothing in {file}'
        counts = {}
        for row in rows:
            counts[row['result']] = counts.get(row['result'],0)+1
            fault = [row[key] for key in ('file','line','was','became')]
            if row['result']=='SURVIVED':
                if fault in allowed:
                    counts['equivalent'] = counts.get('equivalent',0)+1
                else:
                    unexplained.append(fault)
        summary[file] = counts
    if unexplained:
        for fault in unexplained:
            print('SURVIVED', *fault, sep='\t')
        raise RuntimeError(f'{len(unexplained)} unexplained survivors')
    return summary

if __name__=='__main__':
    print(mutations(Path(sys.argv[1]).resolve(),sys.argv[2:]))
