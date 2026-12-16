"""Replay CLI preflight queries using the same two ABI and three-way comparators."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
import group_runner as g
import cases
sys.path.insert(0,str(cases.common))
import check
import capture
import controls
import preflight_vectors

def main():
    common=cases.common
    check.syntax(common)
    capture.prepare(common)
    seen=cases.collect()
    preflight_vectors.generate(g.repo.parent,g.work)
    if (g.work/'observed.tsv').read_bytes()!=(g.oracle/'observed.tsv').read_bytes():
        raise RuntimeError('stock calls, exits or source and plan bytes changed')
    assert (g.work/'inputs.sha256').read_bytes()==(g.oracle/'inputs.sha256').read_bytes()
    count=sum(row[3] for row in seen)
    probes=[row for row in seen if row[1].startswith('probe_')]
    g.evidence['cases']=dict(original=len(seen)-len(probes),independent=len(probes),
                             total_calls=count,independent_calls=sum(r[3] for r in probes))
    assert len(g.evidence['reference_failures'])==1
    native=g.run(2,'native_abi',['./compare'])
    assert f'{count} native vectors matched' in native
    g.evidence['native_vectors']=native.strip()
    wasm=g.run(2,'wasm_abi',['node','scan.js','syntax.wasm'])
    assert f'{count} Wasm scans matched' in wasm
    g.evidence['wasm_vectors']=wasm.strip()
    for m in ['tokens','round','results','inputs']:
        g.run(2,m,[g.laser,'test',m+'_test.lsrk'])
    g.wasm_replay('round_wasm',('round',))
    g.wasm_replay('results_wasm',('results',))
    g.wasm_replay('inputs_wasm',('inputs',))
    controls.run(arguments=False,additional=[
        ('protocol','inputs',[
            ('if suffix!=json:', 'if suffix==json:'),
            ('return (status==0)==(reply[1]==93)','return (status==0)!=(reply[1]==93)')],['input','cli'])])

if __name__=='__main__':
    g.finish(main)
