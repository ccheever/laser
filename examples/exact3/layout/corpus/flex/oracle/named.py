"""Continue after each failing control in the unmodified upstream seed runner."""
import json
from pathlib import Path
import re

from check import OUT, RUST, run


def audit(workspace, rules, env, results):
    script = Path('layout/corpus/tests/flex-seeds/check.py')
    assert (workspace / script).read_bytes() == (RUST / script).read_bytes()
    pending = [name for name, rule in rules.items() if rule['families'] != ['drawn']]
    passed = {}
    errors = {}
    results.update(total=len(pending), passed=passed, failures=errors)
    while pending:
        # Failed runs stop on the first bad rule. Reuse the script's own
        # name selection to reach the next rule in a fresh temporary tree.
        status, data = run('python3', script, *pending, cwd=workspace, env=env, failure=None)
        (OUT / f'named-{len(errors)}.log').write_bytes(data)
        log = data.decode(errors='replace')
        for name, count in re.findall(r'^([\w-]+): (\d+) named edges$', log, re.M):
            assert pending and pending[0] == name and int(count) > 0, (name, count)
            passed[pending.pop(0)] = int(count)
        if status:
            assert pending, log[-500:]
            name = pending.pop(0)
            # Never attribute a baseline/build issue to just the next rule.
            if f'{name}: expected exactly one rule' in log:
                assert name in results['missing_anchors']
                reason = next(line for line in log.splitlines() if line.startswith(name + ': '))
            elif f'{name}: removing the rule must break' in log or f'/{name}.tsv' in log:
                reason = log[log.rfind('\n--- ')+1:] if '\n--- ' in log else log[-1000:]
            else:
                raise RuntimeError(log[-2000:])
            errors[name] = dict(exit=status, reason=reason.replace(str(OUT), '$TMPDIR'))
        else:
            assert not pending, pending
        print('Named removals', len(passed), 'matched,', len(errors), 'failed,', len(pending), 'pending', flush=True)
    assert len(passed) + len(errors) == results['total']
    Path('flex/named.json').write_text(json.dumps(results, indent=2) + '\n')
    return 1 if errors else 0
