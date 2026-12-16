import json
from pathlib import Path
import re


def verify(run, work, laser, modules):
    names = [m+'.lsrk' for m in modules]
    data = json.loads(run(laser,'test',*names,'--json','--pilot-fuel','300000000'))
    assert data['ok'] and not data['failed'] and not data['entry_errors']
    assert [e['path'] for e in data['entries']] == names
    assert data['arms']==['native-o3','native-asan-ubsan','pilot']
    counts = {}
    for entry,module in zip(data['entries'],modules):
        name = entry['path']
        assert entry['status']=='complete' and entry['tests']
        tests = [t['name'] for t in entry['tests']]
        assert tests==re.findall(r'^pub fn (test_cli_vnext_cases_\w+)\(', (work/name).read_text(),re.M)
        assert all(t['status']=='passed' for t in entry['tests'])
        print(name, len(tests),'tests on',data['arms'])
        checks = run(laser,'verify',name,'--lean')
        assert ' Error line' not in checks
        native = run(laser,'build',name,'--lean','--release','--static-lib','lib'+module+'.a',
                     '--emit-abi','abi')
        wasm = run(laser,'build',name,'--lean','--release','--target=wasm32',
                   '--wasm-ld-arg','-zstack-size=2097152','-o',module+'.wasm',
                   *[v for t in tests for v in ['--wasm-export','laser_'+t]])
        executed = int(run('node',Path.cwd()/'oracle/wasm.js',module+'.wasm',*tests))
        assert executed==len(tests)
        counts[module] = dict(passed=len(tests), wasm=executed)
        for key, text, pattern in [('verify',checks,r'(\d+)/(\d+) sites Lean-certified'),
                                   ('native_build',native,r'LEAN (\d+)/(\d+)'),
                                   ('wasm_build',wasm,r'LEAN (\d+)/(\d+)')]:
            approved,total = map(int,re.search(pattern,text).groups())
            counts[module][key]=dict(approved=approved,residual=total-approved)
    assert sum(m['passed'] for m in counts.values())==data['passed']
    return dict(arms=data['arms'],passed=data['passed'],modules=counts)
