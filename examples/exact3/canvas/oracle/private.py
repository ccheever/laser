"""Extra boundary tests found by kmutate, with no Rust data needed."""
import json
import os
import re
import subprocess
from witness import subset


def regressions(src, work, joined):
    private = (src / 'oracle/private.lsrk').read_text()
    tests = re.findall(r'^fn (test_canvas_private_\w+)\(', private, re.M)
    # The family selector follows declarations from its roots. Put the
    # new tests before the generated calls, alongside other K tests.
    cut = joined.index('@export_abi\nfn test_canvas_vectors_0()')
    source = joined[:cut] + private + '\n' + joined[cut:]
    path = work / 'private.lsrk'
    path.write_text(subset(source, [], tests))
    laser = os.environ['LASER']
    cmd = [laser, 'test', path, '--target=native64']
    p = subprocess.run(cmd, capture_output=True, text=True)
    result = p.stdout + p.stderr
    (work / 'private.log').write_text(result)
    print(result, flush=True)
    assert p.returncode == 0 and f'{len(tests)}/{len(tests)} passed' in result
    report = {'tests': tests, 'three_arm_tests': len(tests), 'sites': {}}
    for target in ['native64', 'wasm32']:
        cmd = [laser, 'verify', path, '--target=' + target, '--lean', '--json']
        result = subprocess.check_output(cmd)
        (work / ('private-' + target + '.json')).write_bytes(result)
        d = json.loads(result)
        assert d['ok'] and d['lean_certify_ok'] and d['verification_mode'] == 'lean4'
        report['sites'][target] = {
            'approved': d['lean_approved_sites'],
            'residual': d['lean_total_sites'] - d['lean_approved_sites'],
        }
    wasm = work / 'private.wasm'
    subprocess.run([laser, 'build', path, '--release', '--lean', '--target=wasm32',
                    '--wasm-ld-arg', '-z', '--wasm-ld-arg', 'stack-size=1048576',
                    '-o', wasm], check=True)
    result = subprocess.check_output(['node', src / 'oracle/run-wasm.cjs', wasm], text=True)
    (work / 'private-wasm.log').write_text(result)
    report['wasm_tests'] = int(result.split()[0])
    assert report['wasm_tests'] == len(tests)
    report['commands'] = ['laser test private.lsrk --target=native64',
                          'laser verify private.lsrk --lean --target={native64,wasm32}',
                          'laser build private.lsrk --release --lean --target=wasm32',
                          'node oracle/run-wasm.cjs private.wasm']
    return report
