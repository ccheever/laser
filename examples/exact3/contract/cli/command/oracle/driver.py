"""Check the command group against the Rust pin and live build subprocesses."""
from pathlib import Path
import hashlib
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
import group_runner as g
import cases
import prepare
sys.path.insert(0,str(cases.common))
import check
import capture
import controls
import observations

def exact(actual,expected):
    a=hashlib.sha256(actual.read_bytes()).hexdigest()
    b=hashlib.sha256(expected.read_bytes()).hexdigest()
    if a!=b:raise RuntimeError(f'{actual.name}: expected {b}, got {a}')

def replay(module):
    p=g.work/(module+'_test.lsrk')
    count=p.read_text().count('pub fn test_cli_')
    assert count>0
    g.run(2,module,[g.laser,'test',p.name])
    assert g.evidence['rungs']['2'][-1]['passed']==count

def main():
    check.syntax(cases.common)
    capture.prepare(cases.common)
    seen=cases.collect()
    assert not g.evidence.get('reference_failures')
    observations.generate(g.repo.parent,g.work)
    exact(g.work/'observed.tsv',g.oracle/'cases/observed.tsv')
    exact(g.work/'inputs.sha256',g.oracle/'inputs.sha256')
    count=sum(row[3] for row in seen)
    probes=[row for row in seen if row[1].startswith('probe_')]
    skipped=[name for group,name,index,_,_ in seen if 'SKIP:' in (g.work/group/f'{index}.log').read_text()]
    g.evidence['cases']=dict(original=len(seen)-len(probes),independent=len(probes),skipped=skipped,
                             total_calls=count,independent_calls=sum(r[3] for r in probes))
    native=g.run(2,'native_abi',['./compare'])
    assert f'{count} native vectors matched' in native
    g.evidence['native_vectors']=native.strip()
    wasm=g.run(2,'wasm_abi',['node','scan.js','syntax.wasm'])
    assert f'{count} Wasm scans matched' in wasm
    g.evidence['wasm_vectors']=wasm.strip()
    for module in ('tokens','round','results','inputs'):
        replay(module)
        if module=='inputs':
            import inputs
            inputs.wasm(g.work)
            g.wasm_replay('inputs_wasm',('joined',))
        elif module!='tokens':
            g.wasm_replay(module+'_wasm',(module,))
    controls.run(arguments=False,additional=[
        ('protocol','inputs',[
            ('if n<=0: return false','if n>0: return false'),
            ('return refusal==(status==1)','return refusal!=(status==1)')],['toml','cli'])])
    prepare.generate()
    exact(g.work/'vectors.sha256',g.oracle/'vectors.sha256')
    for module in prepare.modules:
        g.run(1,'lean_'+module,[g.laser,'build',module+'.lsrk','--release','--lean'])
        replay(module)
        g.wasm_replay(module+'_wasm',(module,))
    for module in prepare.modules:
        g.audit(module)

if __name__=='__main__':
    g.finish(main)
