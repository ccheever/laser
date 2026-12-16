"""Replay CLI route queries using the same two ABI and three-way comparators."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
import group_runner as g
import cases
sys.path.insert(0,str(cases.common))
import check
import capture
import controls
import route_vectors

def main():
    common=cases.common
    check.syntax(common)
    capture.prepare(common)
    seen=cases.collect()
    route_vectors.generate(g.repo.parent,g.work)
    if (g.work/'observed.tsv').read_bytes()!=(g.oracle/'observed.tsv').read_bytes():
        raise RuntimeError('stock calls, exits or source and plan bytes changed')
    assert (g.work/'pages.sha256').read_bytes()==(g.oracle/'pages.sha256').read_bytes()
    count=sum(row[3] for row in seen)
    probes=[row for row in seen if row[1].startswith('probe_')]
    g.evidence['cases']=dict(original=len(seen)-len(probes),independent=len(probes),
                             total_calls=count,independent_calls=sum(r[3] for r in probes))
    assert len(g.evidence['reference_failures'])==9
    native=g.run(2,'native_abi',['./compare'])
    assert f'{count} native vectors matched' in native
    g.evidence['native_vectors']=native.strip()
    wasm=g.run(2,'wasm_abi',['node','scan.js','syntax.wasm'])
    assert f'{count} Wasm scans matched' in wasm
    g.evidence['wasm_vectors']=wasm.strip()
    for m in ['tokens','round','results','pages']:
        g.run(2,m,[g.laser,'test',m+'_test.lsrk'])
    g.wasm_replay('round_wasm',('round',))
    g.wasm_replay('results_wasm',('results',))
    g.wasm_replay('pages_wasm',('pages',))
    controls.run(arguments=False)
    stage=g.work/'negative'
    old='e.field==field'
    data=(g.work/'pages_test.lsrk').read_text()
    assert data.count(old)==1
    (stage/'pages_test.lsrk').write_text(data.replace(old,'e.field!=field'))
    output=g.run(2,'reject_pages',[g.laser,'test','pages_test.lsrk'],cwd=stage,exits=(1,))
    assert 'FAIL test_cli_page_' in output and '1/23 passed' in output
    g.evidence['rungs']['2'][-1].update(negative=True,mutations=[[old,'e.field!=field']])

if __name__=='__main__':
    g.finish(main)
