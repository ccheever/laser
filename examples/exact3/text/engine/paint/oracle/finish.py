"""Check fixed results, owner sessions, streams and recorded mutation inputs."""
import csv
import hashlib
import json
from pathlib import Path
import platform
from session import root, here, check
from run import compiler_pin,run,scratch,commands,test,laser
from many import check as streams
from sweep import verify
import vendor
import answer
import re

def zeros():
    run('rustc','-O',root/'oracle/zero.rs','-o','zeros')
    rows=[list(map(int,r.split())) for r in run('./zeros').splitlines()]
    assert len(rows)==4 and len({tuple(r[:2]) for r in rows})==4
    arm=str(platform.machine() in ('arm64','aarch64')).lower()
    body=['@export_abi','fn test_te_host_zeros() -> bool:']
    for a,b,lo,hi,flo,fhi in rows:
        for op,expected,narrow in [('min',lo,flo),('max',hi,fhi)]:
            call=f'te_paint_{op}(a: f64_from_bits({hex(a)}), b: f64_from_bits({hex(b)}), arm: {arm})'
            body.append(f'\tif f64_to_bits({call})!={hex(expected)}: return false')
            body.append(f'\tif f32_to_bits(f64_to_f32({call}))!={hex(narrow)}: return false')
    return '\n'.join([*body,'\treturn true','']),rows

def finish():
    path=root/'evidence.json'
    result=json.loads(path.read_text())
    assert result['ok'] and result['compiler_pin']==compiler_pin()
    assert result['rungs']['1']['wasm']==result['rungs']['2']['passed_per_arm']
    for name,digest in result['rungs']['2']['sha256'].items():
        assert digest==hashlib.sha256((root/'oracle/vectors'/(name+'.bin')).read_bytes()).hexdigest(),name
    result['base']=vendor.check()
    result['internal_session']=check()
    result['internal_session']['commands']=commands.copy()
    start=len(commands)
    probe,rows=zeros()
    extra=[root/'oracle/ink_test.lsrk',root/'oracle/refusals.lsrk',*sorted((root/'oracle/guards').glob('*.lsrk'))]
    src=(scratch/'session.lsrk').read_text()+'\n'+'\n'.join(p.read_text() for p in extra)+'\n'+probe
    count=test(src,'guards')
    run(laser,'build','guards.lsrk','--target=wasm32','--release','--lean','-o','replay.wasm')
    wasm=int(run('node',here/'oracle/wasm.mjs'))
    assert wasm==count and count>=8
    result['owner']=dict(lean=json.loads((scratch/'ink.json').read_text()),passed_per_arm=count,
                         wasm=wasm,zero_pairs=rows,commands=commands[start:])
    result['line_comparison']=answer.check()
    first=len(commands)
    counts={}
    for checks in ('yes','no'):
        run('rustc','--edition=2021','--test','-O','-C','overflow-checks='+checks,
            root/'oracle/limits.rs','--extern','engine_k=libengine_k.rlib','-Lnative=.','-o','limits')
        log=run('./limits')
        passing=re.findall(r'^test (\S+).* \.\.\. ok$',log,re.M)
        expected=re.findall(r'#\[test\]\s*(?:#\[should_panic.*?\]\s*)?fn (\w+)',(root/'oracle/limits.rs').read_text())
        assert sorted(passing)==sorted(expected) and expected,log
        counts[checks]=len(passing)
    result['limit_tests']=dict(passed_by_overflow_checks=counts,commands=commands[first:])
    result['generated']=streams(1_000_000)
    cases=verify()
    with (root/'mutation-sample.tsv').open() as f:
        assert cases==list(csv.DictReader(f,delimiter='\t'))
    with (root/'mutation-survivors.tsv').open() as f:
        explained={(r['file'],r['line'],r['change']) for r in csv.DictReader(f,delimiter='\t') if r['reason']}
    survived={(r['file'],r['line'],r['was']+' to '+r['became']) for r in cases if r['result']=='SURVIVED'}
    assert survived==explained
    result['sample']=dict(command='python3 oracle/sweep.py verify',seed=1,edited_per_file=40,
        refused=sum(r['result']=='refused' for r in cases),equivalent=len(survived),
        historical={'session':10,'ends':10},records=['oracle/sample-*.json','oracle/guards','oracle/historical.json','mutation-survivors.tsv'])
    result['source_sha256']={str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest()
        for p in sorted(root.rglob('*')) if p.is_file() and p.suffix in ('.lsrk','.py','.rs','.sh','.txt','.bin')}
    path.write_text(json.dumps(result,indent=2)+'\n')
    print('session',result['internal_session']['passed_per_arm'],'owner and guards',count,'sample',result['sample'])

if __name__=='__main__':
    finish()
