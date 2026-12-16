"""Replay CLI warning queries using the same two ABI and three-way comparators."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
import group_runner as g
import cases
sys.path.insert(0,str(cases.common))
import check
import capture
import controls
import warning_vectors

def main():
    common=cases.common
    check.syntax(common)
    capture.prepare(common)
    seen=cases.collect()
    warning_vectors.generate(g.repo.parent,g.work)
    if (g.work/'observed.tsv').read_bytes()!=(g.oracle/'observed.tsv').read_bytes():
        raise RuntimeError('stock calls, exits or source and plan bytes changed')
    count=sum(row[3] for row in seen)
    probes=[row for row in seen if row[1].startswith('probe_')]
    g.evidence['cases']=dict(original=len(seen)-len(probes),independent=len(probes),
                             total_calls=count,independent_calls=sum(r[3] for r in probes))
    assert not g.evidence.get('reference_failures')
    native=g.run(2,'native_abi',['./compare'])
    assert f'{count} native vectors matched' in native
    g.evidence['native_vectors']=native.strip()
    wasm=g.run(2,'wasm_abi',['node','scan.js','syntax.wasm'])
    assert f'{count} Wasm scans matched' in wasm
    g.evidence['wasm_vectors']=wasm.strip()
    for m in ['tokens','round','results']:
        g.run(2,m,[g.laser,'test',m+'_test.lsrk'])
    g.run(2,'depth',[g.laser,'test','depth_test.lsrk','--pilot-fuel','12000000000'])
    g.wasm_replay('round_wasm',('round',),stack_bytes=1048576)
    g.wasm_replay('results_wasm',('results',))
    controls.run(arguments=False)

if __name__=='__main__':
    g.finish(main)
