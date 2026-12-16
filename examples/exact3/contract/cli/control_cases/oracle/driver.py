"""Replay CLI control queries using the same two ABI and three-way comparators."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
import group_runner as g
import cases
sys.path.insert(0,str(cases.common))
import check
import capture
import controls
import control_vectors

def main():
    common=cases.common
    check.syntax(common)
    capture.prepare(common)
    seen=cases.collect()
    control_vectors.generate(g.repo.parent,g.work)
    if (g.work/'observed.tsv').read_bytes()!=(g.oracle/'observed.tsv').read_bytes():
        raise RuntimeError('stock calls, exits or source and plan bytes changed')
    count=sum(row[3] for row in seen)
    probes=[row for row in seen if row[1].startswith('probe_')]
    g.evidence['cases']=dict(original=len(seen)-len(probes),independent=len(probes),
                             total_calls=count,independent_calls=sum(r[3] for r in probes))
    assert len(g.evidence['reference_failures'])==7
    native=g.run(2,'native_abi',['./compare'])
    assert f'{count} native vectors matched' in native
    g.evidence['native_vectors']=native.strip()
    wasm=g.run(2,'wasm_abi',['node','scan.js','syntax.wasm'])
    assert f'{count} Wasm scans matched' in wasm
    g.evidence['wasm_vectors']=wasm.strip()
    for m in ['tokens','round','results','denied','design']:
        g.run(2,m,[g.laser,'test',m+'_test.lsrk'])
    g.wasm_replay('round_wasm',('round',))
    g.wasm_replay('results_wasm',('results',))
    g.wasm_replay('denied_wasm',('denied',))
    g.wasm_replay('design_wasm',('design',))
    controls.run(arguments=False)
    # Admit a hidden popover in the private copy and require the precise
    # diagnostic comparison to fail, independently of the lexer probe.
    stage=g.work/'negative'
    p=stage/'denied.lsrk'
    old='if cl_same(a: row,b: b"popover"): return 7'
    data=p.read_text()
    assert data.count(old)==1
    p.write_text(data.replace(old,old[:-1]+'0'))
    (stage/'denied_test.lsrk').write_bytes((g.work/'denied_test.lsrk').read_bytes())
    output=g.run(2,'reject_popover',[g.laser,'test','denied_test.lsrk'],cwd=stage,exits=(1,))
    assert 'FAIL test_cli_deny_' in output and '28/29 passed' in output
    g.evidence['rungs']['2'][-1].update(negative=True,mutations=[[old,old[:-1]+'0']])

if __name__=='__main__':
    g.finish(main)
