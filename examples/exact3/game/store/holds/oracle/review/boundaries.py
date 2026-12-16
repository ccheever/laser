"""Run G3/M5 and M11 on the actual transitions, including freestanding Wasm."""
import json
from pathlib import Path
import re

from bounded import fixture, storage


def check(work,driver):
    source=Path('types.lsrk').read_text()+'\n'+Path('holds/stack.lsrk').read_text()
    tests=Path('holds/oracle/review/lending.lsrk').read_text()
    borrowed=''.join(map(fixture,re.split(r'(?=^pub fn )',tests,flags=re.M)))
    source_bounded=Path('holds/bounded.lsrk').read_text()+'\n'+storage(source)
    result={}
    for name,code,cases in [('arena',source,tests),('bounded',source_bounded,borrowed)]:
        unit=work/('lending_'+name+'.lsrk')
        cases=cases.replace('pub fn test_gs_', '@export_abi\npub fn test_gs_')
        unit.write_text(code+'\n'+cases)
        passed=json.loads(driver.run(driver.laser,'test',unit,'--json'))
        assert passed['ok'] and passed['passed']==3
        wasm=unit.with_suffix('.wasm')
        driver.run(driver.laser,'build',unit,'--target=wasm32','--release','--lean','-o',wasm)
        count=int(driver.run('node','oracle/wasm.js',wasm))
        assert count==passed['passed']
        result[name]=dict(tests=passed['passed'],arms=passed['arms'],wasm_tests=count,
                          source_sha256=driver.digest(unit.read_text()),
                          wasm32=driver.verify(unit,'wasm32'),rejected=[])
        mutations=[('M5','h.shape.terms.count==0','h.shape.terms.count<=1',
                    {'test_gs_row_over_query','test_gs_query_over_query'})]
        if name=='arena':
            mutations.append(('M11','slot>=stack.len','slot>stack.len',{'test_gs_release_end'}))
        for label,old,new,expected in mutations:
            assert code.count(old)==1
            mutant=work/(name+'_'+label+'.lsrk')
            mutant.write_text(code.replace(old,new)+'\n'+cases)
            failed=json.loads(driver.run(driver.laser,'test',mutant,'--json',reject=True))
            assert {row['test'] for row in failed['failures']}==expected,failed
            result[name]['rejected'].append(label)
    return result
