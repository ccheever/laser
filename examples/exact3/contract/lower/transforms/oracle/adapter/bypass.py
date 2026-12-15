"""Inject one early return per linked export, in independent test processes."""
import json
import subprocess
from pathlib import Path

def check_bypasses(work, dst, env, tests, reached):
    entries = json.loads((work/'entries.json').read_text())
    missing = set(entries) - set(reached)
    assert not missing, f'K calls absent from supplementary tests: {sorted(missing)}'
    cmd = ['cargo','test','--offline','--locked','-p','contract-lower',
           '--lib','--no-run','--message-format=json']
    artifacts = subprocess.check_output(cmd, cwd=dst, env=env, text=True)
    executables = [item['executable'] for item in map(json.loads,artifacts.splitlines())
                   if item.get('executable') and item['target']['name']=='contract_lower']
    binary, = executables
    probe = work/'bypass'
    probe.mkdir(exist_ok=True)
    trace, hit = probe/'trace', probe/'hit'
    vectors, details = probe/'vectors.tsv', probe/'trees.txt'
    outcomes = {}
    for name in entries:
        for path in [trace, hit, vectors, details]:
            path.unlink(missing_ok=True)
        changed = dict(env, TRANSFORMS_BYPASS=name, TRANSFORMS_TRACE=str(trace),
                       TRANSFORMS_HIT=str(hit), TRANSFORM_VECTORS=str(vectors),
                       TRANSFORM_DETAILS=str(details))
        with (probe/(name+'.log')).open('wb') as log:
            run = subprocess.run([binary, '--exact', *tests], cwd=dst/'contract/lower',
                                 env=changed, stdout=log, stderr=subprocess.STDOUT, timeout=60)
        assert hit.read_text()==name, f'{name} was never called'
        seen=set(trace.read_text().splitlines()) if trace.exists() else set()
        assert name not in seen
        if run.returncode:
            reason='fixture failed'
        elif vectors.read_bytes()!=(work/'vectors.tsv').read_bytes():
            reason='vector mismatch'
        elif details.read_bytes()!=(work/'reference-trees.txt').read_bytes():
            reason='syntax mismatch'
        else:
            raise AssertionError(f'No result changed when {name} was bypassed')
        outcomes[name]=reason
    return dict(command=' '.join(cmd),tests=tests,refused=outcomes)
