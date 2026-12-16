"""Check the exact replay programs and compiler behind each kmutate result."""
import csv, json, os, sys
from pathlib import Path
import sweep

here = Path(__file__).parent
records = here/'sweeps'
def programs():
    core=sweep.original()
    for path in (here.parent/'SOURCES.txt').read_text().splitlines():
        name=Path(path).stem
        focused=name in ('image','text','samples','reader')
        source=sweep.unit(name) if focused else core
        assert (here.parent/path).read_text() in source, path
        cmd='python3 -B gradients/oracle/sweep.py'+(' '+name if focused else '')
        yield name,source,cmd

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def collect(pin,refresh=False):
    survivors=rows(here.parent/'mutation-survivors.tsv')
    expected={} if refresh else {r['file']:r for r in rows(here/'sweeps.tsv')}
    stats={}
    for name,program,replay in programs():
        filename=name+'.lsrk'
        report=records/(name+'.tsv')
        run=f"kmutate gradients/{filename} --root . --run '{replay}' --jobs 2 --max 40"
        items=rows(report)
        assert len(items)==40 and all(r['file']=='gradients/'+filename for r in items)
        alive=[r for r in items if r['result']=='SURVIVED']
        for r in alive:
            assert any(x['file']==filename and x['line']==r['line'] and x['reason'] for x in survivors),r
        refused=sum(r['result']=='refused' for r in items)
        assert refused+len(alive)==len(items)
        digest=sweep.digest(pin+'\n'+run+'\n'+program+report.read_text())
        stats[filename]=dict(file=filename,seeded=str(len(items)),refused=str(refused),
                             equivalent=str(len(alive)),sha256=digest,command=run)
        if not refresh:
            assert expected[filename]==stats[filename],f'Rerun {run} --out gradients/oracle/sweeps/{name}.tsv'
    if refresh:
        with (here/'sweeps.tsv').open('w') as f:
            writer=csv.DictWriter(f,fieldnames=next(iter(stats.values())).keys(),delimiter='\t',lineterminator='\n')
            writer.writeheader()
            writer.writerows(stats.values())
    else:
        assert stats==expected
    return stats

if __name__=='__main__':
    assert sys.argv[1:]==['--record']
    print(json.dumps(collect(os.environ['K_PIN'],True),indent=2))
