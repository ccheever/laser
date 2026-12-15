"""Run full-width stock cases and compare any additional controls packets."""
from check import *
from anatomy import anatomy
from diagnostics import diagnostics

def wide():
    for suite,tree,key in [('harvest','reference','wide_ref'),('contract-lower','adapted','wide')]:
        log=(work/(suite+'.log')).read_text()
        binary=re.search(r'Running tests/operand_limits.rs \((.+)\)',log)[1]
        trace=work/(key+'.trace')
        trace.unlink(missing_ok=True)
        env['CL_TRACE']=str(trace)
        run(key,binary,'--ignored','--test-threads=1',cwd=work/tree/'contract/lower',rung=3)
    del env['CL_TRACE']

def report():
    for key in ['wide_ref','wide']:
        assert 'test result: ok. 3 passed; 0 failed' in (work/(key+'.log')).read_text()
    raw=(work/'wide_ref.trace').read_text().splitlines()
    calls=(work/'wide.trace').read_bytes()
    assert raw and calls
    new=set(raw)-set((here/'vectors.tsv').read_text().splitlines())
    assert not new, "include additional full-width inputs in vectors.tsv"
    result=(work/'diagnostics.log').read_text().strip()
    assert '96 distinct diagnostic sites' in result
    assert '1/1 passed' in (work/'anatomy.log').read_text()
    proof=src/'evidence.json'
    result_data=json.loads(proof.read_text())
    assert result_data['source_sha256']==sha(program().encode())
    result_data['supplement']=dict(command='python3 -B oracle/supplement.py',
        diagnostics=result,anatomy_three_arm=1,operand_command='$OPERAND_LIMITS --ignored --test-threads=1',
        operand_reference=3,operand_adapter=3,operand_calls=len(calls),operand_unique=len(set(raw)),
        extra_vectors=len(new))
    proof.write_text(json.dumps(result_data,indent=2)+'\n')

if __name__=='__main__':
    wide()
    diagnostics()
    anatomy()
    report()
