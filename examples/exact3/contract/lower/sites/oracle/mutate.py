"""Run each seeded edit in a fresh copy, with the same joined dependencies."""
import csv, os, subprocess, sys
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
command='if [ -n "${BASH_ENV:-}" ]; then . "$BASH_ENV"; fi; cat "$SITES_PREFIX" '+' '.join(parts)+' "$SITES_REPLAY" > trial.lsrk && "$LASER" test trial.lsrk'
def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

with (src/'mutation-survivors.tsv').open() as f:
    allowed={key(row) for row in csv.DictReader(f,delimiter='\t') if row['reason'].strip()}

args=sys.argv[1:]
extra=args[:1]==['--extra']
if extra:
    args=args[1:]
seed,limit=(2026,12) if extra else (1243,8)
for part in args or parts:
    assert part in parts
    stem=part+'.extra' if extra else part
    report=work/(stem+'.tsv')
    report.unlink(missing_ok=True)
    log=work/(stem+'.mutations')
    with log.open('w') as f:
        p=subprocess.run(['kmutate',part,'--root','.','--run',command,'--max',str(limit),'--seed',str(seed),
                          '--out',str(report)],cwd=src,stdout=f,stderr=subprocess.STDOUT)
    print(part,p.returncode,log.read_text()[-2000:],flush=True)

    if not report.exists():
        sys.exit(f'{part}: kmutate produced no sample report, see output above')
    with report.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==limit and all(r['file']==part for r in rows)
    survivors=[r for r in rows if r['result']=='SURVIVED']
    assert all(r['result'] in ('SURVIVED','refused') for r in rows),rows
    assert all(key(r) in allowed for r in survivors),survivors
    assert p.returncode==int(bool(survivors)),part
