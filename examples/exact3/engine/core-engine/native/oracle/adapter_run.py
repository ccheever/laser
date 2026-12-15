from overlay import cargo, root, prepare, tmp, env, original
from adapter.install import install
import re
import shutil
import subprocess

def failure_output(text):
    failures = re.findall(r'^failures:\n\n---- .*?^test result: FAILED\..*?$', text, re.M|re.S)
    start = text.find('error[')
    detail = '\n'.join(failures) if failures else text[start if start>=0 else -2600:]
    return re.sub(r'\(\d+\) panicked at', 'panicked at', detail.strip().replace(str(tmp),'$TMPDIR'))

def record(name, args, results):
    code, text = cargo(name, *args)
    counts = re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored', text)
    result = results[name] = dict(command='cargo test --offline --locked '+' '.join(args),
                                passed=sum(int(a) for a,b,c in counts),
                                failed=sum(int(b) for a,b,c in counts),
                                ignored=sum(int(c) for a,b,c in counts), exit=code)
    print(result, flush=True)
    if code:
        result['output'] = failure_output(text)
    return code, text

def diagnostic(results):
    example = root/'engine/core-engine/examples/ce_regen.rs'
    example.parent.mkdir(exist_ok=True)
    shutil.copy('oracle/regen.rs', example)
    fixture = 'engine/core-link/tests/fixtures/body.expr'
    try:
        cmd = ['cargo','run','--offline','--locked','-p','exact-core-engine','--example','ce_regen']
        output = subprocess.check_output(cmd, cwd=root, env=env)
        assert b'clipboard:' in output
        (root/fixture).write_bytes(output)
        example.unlink()
        record('diagnostic', ['-p','exact-core-engine','--test','*','--no-fail-fast'], results)
        results['diagnostic']['external_fixture_only'] = ' '.join(cmd)
    finally:
        example.unlink(missing_ok=True)
        shutil.copy(original/fixture, root/fixture)

def integrate(controls):
    results = {}
    prepare()
    engine = ['-p','exact-core-engine']
    record('reference', engine+['--test','contract'], results)
    record('reference_oracle', engine+['--test','oracle'], results)
    install(root, tmp/'abi')
    from probes import adapter_control,stale_child
    controls['skip_negative']=adapter_control()
    controls['removed_child']=stale_child()
    record('unit', engine+['--lib'], results)
    record('worker', ['-p','exact-engine-worker'], results)
    record('views', engine+['--test','native_views'], results)
    code, text = record('engine', engine, results)
    if code and 'missing field `clipboard`' in text and 'core-link/tests/fixtures/body.expr' in text:
        diagnostic(results)
    return results

if __name__=='__main__':
    integrate({})
