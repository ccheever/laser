import test_report
"""Exercise the dependency's own tests in both release artifacts."""
import os,subprocess,json
from pathlib import Path

def test(work):
    source=work/'ce.lsrk'
    command=[os.environ['LASER'],*test_report.arguments(source),'--target=native64']
    run=test_report.report(subprocess.check_output(command),source)
    assert run['ok'] and run['passed'] and run['arms']==['native-o3','native-asan-ubsan','pilot']
    output=subprocess.check_output(['node','vendor/engine/core-eval/oracle/wasm.js',work/'ce.wasm'],text=True)
    tests=output.strip().splitlines()
    assert len(tests)==run['passed'] and len(set(tests))==len(tests)
    return dict(commands=['$LASER test $TMPDIR/ce.lsrk --native-timeout-ms 3600000 --json --target=native64',
                           'node vendor/engine/core-eval/oracle/wasm.js $TMPDIR/ce.wasm'],
                passed=run['passed'],arms=run['arms'],wasm=len(tests))

if __name__=='__main__':
    print(json.dumps(test(Path(os.environ['TMPDIR']))))
