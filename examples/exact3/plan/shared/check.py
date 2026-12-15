"""Check the shared K modules: fresh, verified and tested on both targets.

1. publish.py --check: records.lsrk and rows.lsrk match their sources.
2. Lean verification of rows.lsrk and of its consumer on native64 and wasm32.
3. rows_test.lsrk, a separate module importing both files, on the three
   native arms and as a wasm32 module run by node.
4. R9: every public function of rows.lsrk, skipped by an early return of
   each constant answer its type allows, must fail the native tests or
   the wasm32 run. A trap counts as a refusal (R12).
Prints one JSON object; exits nonzero on any failure.
"""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
laser = os.environ['LASER']
storage = here.parent/'oracle/storage.js'
EMPTY_TABLE = 'PlanTable(first: 0, rows: 0, width: 0, lent: false, source: PlanBytes(offset: 0, len: 0), wire_size: 0)'


def run(*args, cwd):
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    return p.returncode, p.stdout


def skips(text):
    """(function, answer) for each early return a skipped call could give."""
    out = []
    for m in re.finditer(r'(?m)^pub fn (\w+)\(.*\) -> (\w+):\n\tfacets [^\n]*\n', text):
        name, kind = m[1], m[2]
        answers = {'bool': ['true', 'false'], 'u32': ['0', 'PLAN_NONE'],
                   'PlanTable': [EMPTY_TABLE], 'PlanRowsIter': ['PlanRowsIter(front: 0, back: 0)']}[kind]
        out += [(name, answer, m.end()) for answer in answers]
    return out


def suite(work):
    """Native three-arm tests and the wasm32 run; returns (passed, wasm, log)."""
    code, log = run(laser, 'test', 'rows_test.lsrk', '--target=native64', '--pilot-fuel', '200000000', '--json', cwd=work)
    passed = json.loads(log[log.index('{'):])['passed'] if code == 0 else 0
    code, wlog = run(laser, 'build', 'rows_test.lsrk', '--target=wasm32', '--release', '--lean', '-o', 'rows_test.wasm', cwd=work)
    if code == 0:
        code, wlog = run('node', str(storage), 'rows_test.wasm', 'shared_rows', cwd=work)
    wasm = int(re.search(r'matched (\d+)', wlog)[1]) if code == 0 else 0
    return passed, wasm, log + wlog


def main():
    subprocess.run([sys.executable, str(here/'publish.py'), '--check'], check=True)
    result = {}
    base = Path(os.environ.get('TMPDIR', here))
    with tempfile.TemporaryDirectory(prefix='plan-shared.', dir=base) as tmp:
        work = Path(tmp)
        for name in ('records.lsrk', 'rows.lsrk', 'rows_test.lsrk'):
            shutil.copy(here/name, work)
        for module in ('rows', 'rows_test'):
            for target in ('native64', 'wasm32'):
                code, log = run(laser, 'verify', module+'.lsrk', '--target='+target, '--lean', '--json', cwd=work)
                assert code == 0, log[-2000:]
                v = json.loads(log[log.index('{'):])
                assert v['ok'] and v['verification_mode'] == 'lean4' and v['lean_certify_ok'], log[-2000:]
                result['lean_'+module+'_'+target] = {'approved': v['lean_approved_sites'], 'sites': v['lean_total_sites'],
                                                     'residual': len(v['lean_residuals'])}
        passed, wasm, log = suite(work)
        assert passed == 5 and wasm == 5, (passed, wasm, log[-3000:])
        result['tests'] = {'native_three_arm': passed, 'wasm32': wasm}
        text = (here/'rows.lsrk').read_text()
        survivors, refused = [], 0
        for name, answer, at in skips(text):
            (work/'rows.lsrk').write_text(text[:at]+'\tif true: return '+answer+'\n'+text[at:])
            passed, wasm, _ = suite(work)
            if passed == 5 and wasm == 5:
                survivors.append(name+' -> '+answer)
            else:
                refused += 1
        (work/'rows.lsrk').write_text(text)
        result['skips'] = {'refused': refused, 'survivors': survivors}
    print(json.dumps(result), flush=True)
    assert not survivors, survivors


if __name__ == '__main__':
    main()
