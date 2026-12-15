"""Run the unmodified arrival example in a native test driver for both cfg values."""
import json,os
from pathlib import Path

def arrival(run,work,overlay):
    game=overlay/'game'
    probe=game/'2d/tests/g2_arrival.rs'
    assert not probe.exists()
    probe.write_text('''#[path="../examples/picture_wait_wasm.rs"]
mod example;
#[test]
fn arrival() { assert_eq!(example::picture_arrived(),1); }
''')
    results={}
    try:
        for waiting in [False,True]:
            name='waiting' if waiting else 'ready'
            trace=work/('trace-'+name)
            trace.mkdir()
            os.environ['G2_VISITS']=str(trace)
            args=['--','--cfg','exact_picture_wait'] if waiting else []
            report=run('cargo','rustc','--offline','--locked','--message-format=json','-p',
                       'exact-game-2d','--test','g2_arrival',*args,cwd=game)
            artifacts=[json.loads(row) for row in report.splitlines() if row.startswith('{')]
            exe,=[a['executable'] for a in artifacts if a.get('executable') and a['target']['name']=='g2_arrival']
            output=run(exe)
            assert '1 passed; 0 failed' in output
            visited=sorted({row.split('\t')[2] for path in trace.iterdir() for row in path.read_text().splitlines()})
            assert visited and ('g2_wait' in visited)==waiting and ('g2_arrived' in visited)==waiting,visited
            results[name]=visited
    finally:
        probe.unlink()
        os.environ['G2_VISITS']=str(work/'visits')
    return results
