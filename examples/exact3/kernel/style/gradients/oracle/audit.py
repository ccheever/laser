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
        if name in ('session','placement'):
            import bridge
            yield name,bridge.program(name),'python3 -B gradients/oracle/bridge.py '+name
            continue
        focused=name in ('image','text','samples','reader')
        source=sweep.unit(name) if focused else core
        assert (here.parent/path).read_text() in source, path
        cmd='python3 -B gradients/oracle/sweep.py'+(' '+name if focused else '')
        yield name,source,cmd

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def collect(pin,refresh=False,guards=()):
    survivors=rows(here.parent/'mutation-survivors.tsv')
    expected={} if refresh else {r['file']:r for r in rows(here/'sweeps.tsv')}
    stats={}
    for name,program,replay in programs():
        filename=name+'.lsrk'
        report=records/(name+'.tsv')
        run=f"kmutate gradients/{filename} --root . --run '{replay}' --jobs 2 --max 40"
        if name in ('session','placement'):
            run=f"kmutate gradients/{filename} --root . --fast '{replay} fast' --run '{replay} test' --jobs 2 --max 40"
            program+=''.join(p.read_text() for p in [here/'bridge.py',here/'linked.py',here.parents[1]/'oracle/wasm.mjs',here.parents[1]/'oracle/test_report.py'])
        items=rows(report)
        assert (len(items)==40 or (name=='placement' and 0<len(items)<40)) and all(r['file']=='gradients/'+filename for r in items)
        alive=[r for r in items if r['result']=='SURVIVED']
        repaired=[r for r in alive if name=='session' and 'not ks_grad_valid_rows(rows) or' in r['source']]
        if repaired and not refresh: assert len(guards)==2
        for r in alive:
            if r in repaired: continue
            assert any(x['file']==filename and x['line']==r['line'] and x['reason'] for x in survivors),r
        refused=sum(r['result']=='refused' for r in items)
        assert refused+len(alive)==len(items)
        digest=sweep.digest(pin+'\n'+run+'\n'+program+report.read_text())
        stats[filename]=dict(file=filename,seeded=str(len(items)),refused=str(refused),
                             equivalent=str(len(alive)-len(repaired)),sha256=digest,command=run)
        stats[filename]['rechecked']=str(len(repaired))
        if not refresh:
            assert expected[filename]==stats[filename],f'Rerun {run} --out gradients/oracle/sweeps/{name}.tsv'
    if refresh:
        with (here/'sweeps.tsv').open('w') as f:
            writer=csv.DictWriter(f,fieldnames=['file','seeded','refused','equivalent','sha256','command','rechecked'],delimiter='\t',lineterminator='\n')
            writer.writeheader()
            writer.writerows(stats.values())
    else:
        assert stats==expected
    return stats

if __name__=='__main__':
    os.chdir(here.parents[1])
    assert sys.argv[1:]==['--record']
    print(json.dumps(collect(os.environ['K_PIN'],True),indent=2))
