"""Replay CLI vnext queries using the same two ABI and three-way comparators."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
import group_runner as g
import cases
sys.path.insert(0,str(cases.common))
import check
import capture
import controls
import vnext_vectors

def main():
    common=cases.common
    check.syntax(common)
    capture.prepare(common)
    seen=cases.collect()
    vnext_vectors.generate(g.repo.parent,g.work)
    if (g.work/'observed.tsv').read_bytes()!=(g.oracle/'observed.tsv').read_bytes():
        raise RuntimeError('stock calls, exits or source and plan bytes changed')
    assert (g.work/'results.sha256').read_bytes()==(g.oracle/'results.sha256').read_bytes()
    count=sum(row[3] for row in seen)
    probes=[row for row in seen if row[1].startswith('probe_')]
    g.evidence['cases']=dict(original=len(seen)-len(probes),independent=len(probes),
                             total_calls=count,independent_calls=sum(r[3] for r in probes))
    assert len(g.evidence['reference_failures'])==4
    native=g.run(2,'native_abi',['./compare'])
    assert f'{count} native vectors matched' in native
    g.evidence['native_vectors']=native.strip()
    wasm=g.run(2,'wasm_abi',['node','scan.js','syntax.wasm'])
    assert f'{count} Wasm scans matched' in wasm
    g.evidence['wasm_vectors']=wasm.strip()
    for m in ['tokens','round','results']:
        g.run(2,m,[g.laser,'test',m+'_test.lsrk'])
    g.wasm_replay('round_wasm',('round',))
    g.wasm_replay('results_wasm',('results',))
    controls.run(arguments=False,additional=[
        ('edits','results',[
            ('expected.eq_at(r.lo,part)','not expected.eq_at(r.lo,part)'),
            ('return base_accept(s:', 'return not base_accept(s:'),
            ('return base_validate(s:', 'return 1+base_validate(s:')],['repair','json','query'])])

if __name__=='__main__':
    g.finish(main)
