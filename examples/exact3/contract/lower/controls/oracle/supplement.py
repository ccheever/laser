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
    sys.path.insert(0,str(here/'adapter'))
    from integrate import counts
    counts_wide=[counts((work/(key+'.log')).read_text()) for key in ['wide_ref','wide']]
    assert counts_wide[0]==counts_wide[1] and counts_wide[0]['passed']>0
    raw=(work/'wide_ref.trace').read_text().splitlines()
    calls=(work/'wide.trace').read_bytes()
    assert raw and calls
    new=set(raw)-set((here/'vectors.tsv').read_text().splitlines())
    assert not new, "include additional full-width inputs in vectors.tsv"
    result=(work/'diagnostics.log').read_text().strip()
    assert 'distinct diagnostic sites' in result
    passed,total=map(int,re.search(r'(\d+)/(\d+) passed',(work/'anatomy.log').read_text()).groups())
    assert passed==total and passed>0
    proof=work/'evidence.json'
    result_data=json.loads(proof.read_text())
    assert result_data['source_sha256']==sha(program().encode())
    assert counts_wide[0]['passed']==result_data['rung3']['suites']['contract-lower']['ignored']
    result_data['supplement']=dict(command='python3 -B oracle/supplement.py',
        diagnostics=result,anatomy_three_arm=passed,operand_command='$OPERAND_LIMITS --ignored --test-threads=1',
        operand_reference=counts_wide[0]["passed"],operand_adapter=counts_wide[1]["passed"],operand_calls=len(calls),operand_unique=len(set(raw)),
        extra_vectors=len(new))
    proof.write_text(json.dumps(result_data,indent=2)+'\n')

    # The parent runner removes the report in its staged copy to request fresh evidence.
    if not (src/'evidence.json').exists(): shutil.copy(proof,src)
    print('Evidence written to',proof)
if __name__=='__main__':
    wide()
    diagnostics()
    anatomy()
    report()
