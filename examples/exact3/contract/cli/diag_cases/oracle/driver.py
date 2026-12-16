"""Replay CLI diag queries using the same two ABI and three-way comparators."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
import group_runner as g
import cases
sys.path.insert(0,str(cases.common))
import check
import capture
import controls
import diag_vectors

def main():
    common=cases.common
    check.syntax(common)
    capture.prepare(common)
    seen=cases.collect()
    diag_vectors.generate(g.repo.parent,g.work)
    if (g.work/'observed.tsv').read_bytes()!=(g.oracle/'observed.tsv').read_bytes():
        raise RuntimeError('stock calls, exits or source and plan bytes changed')
    assert (g.work/'extra.tsv').read_bytes()==(g.oracle/'extra.tsv').read_bytes()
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
    for m in ['tokens','round','results','names','commands']:
        g.run(2,m,[g.laser,'test',m+'_test.lsrk'])
    g.wasm_replay('round_wasm',('round',))
    g.wasm_replay('results_wasm',('results',))
    for key in ['names','commands']:
        g.wasm_replay(key+'_wasm',(key,))
    controls.run(arguments=False)
    reject('commands','process','return (status==0)==','return (status!=0)==','stdout: b"[]')
    reject('names','motion',')!=CL_NONE',')==CL_NONE','cl_style_names_lookup')

def reject(module,kind,old,new,needle):
    text=(g.work/(module+'_test.lsrk')).read_text()
    intro,*cases=text.split('pub fn test_cli_')
    case=next(s for s in cases if s.startswith(kind+'_') and needle in s)
    if kind=='motion':
        assert case.count(old)==1
        case=case.replace(old,new)
    else:
        assert intro.count(old)==1
        intro=intro.replace(old,new)
    src=intro+'pub fn test_cli_'+case
    stage=g.work/'negative'
    (stage/'bad_test.lsrk').write_text(src)
    result=g.run(2,'reject_'+kind,[g.laser,'test','bad_test.lsrk'],cwd=stage,exits=(1,))
    assert 'FAIL test_cli_'+kind+'_' in result
    step=g.evidence['rungs']['2'][-1]
    assert step['passed']==0 and step['tests']==1
    step.update(negative=True,mutations=[[old,new]])

if __name__=='__main__':
    g.finish(main)
