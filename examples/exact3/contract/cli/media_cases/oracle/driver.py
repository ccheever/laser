"""Replay CLI media queries using the same two ABI and three-way comparators."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
import group_runner as g
import cases
sys.path.insert(0,str(cases.common))
import check
import capture
import controls
import media_vectors
import icons

def main():
    common=cases.common
    check.syntax(common)
    capture.prepare(common)
    seen=cases.collect()
    media_vectors.generate(g.repo.parent,g.work)
    if (g.work/'observed.tsv').read_bytes()!=(g.oracle/'observed.tsv').read_bytes():
        raise RuntimeError('stock calls, exits or source and plan bytes changed')
    n=icons.forms(g.repo.parent,g.work,g.rust,g.repo.parent/'vendor/kernel/schema',media_vectors.literal)
    assert (g.work/'readers.sha256').read_bytes()==(g.oracle/'readers.sha256').read_bytes()
    count=sum(row[3] for row in seen)
    probes=[row for row in seen if row[1].startswith('probe_')]
    g.evidence['cases']=dict(original=len(seen)-len(probes),independent=len(probes),
                             total_calls=count,independent_calls=sum(r[3] for r in probes))
    assert len(g.evidence['reference_failures'])==2
    native=g.run(2,'native_abi',['./compare'])
    assert f'{count} native vectors matched' in native
    g.evidence['native_vectors']=native.strip()
    wasm=g.run(2,'wasm_abi',['node','scan.js','syntax.wasm'])
    assert f'{count} Wasm scans matched' in wasm
    g.evidence['wasm_vectors']=wasm.strip()
    for m in ['tokens','round','results','forms']:
        g.run(2,m,[g.laser,'test',m+'_test.lsrk'])
    g.wasm_replay('round_wasm',('round',))
    g.wasm_replay('results_wasm',('results',))
    g.wasm_replay('forms_wasm',('forms',))
    icons.compare(g,n)
    controls.run(arguments=False)
    stage=g.work/'negative'
    data=(g.work/'forms_test.lsrk').read_text()
    key='if t.a==t.b or sc_delim(s:d,pos:0,c:58)!=d.len: return 0'
    assert data.count(key)==1
    (stage/'forms_test.lsrk').write_text(data.replace(key,key.replace('t.a==t.b or ','')))
    output=g.run(2,'reject_icon',[g.laser,'test','forms_test.lsrk'],cwd=stage,exits=(1,))
    assert 'FAIL test_cli_icon_' in output
    g.evidence['rungs']['2'][-1].update(negative=True,mutations=[[key,key.replace('t.a==t.b or ','')]])

if __name__=='__main__':
    g.finish(main)
