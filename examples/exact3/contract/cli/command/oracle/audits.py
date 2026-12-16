"""Pin the entire staged import closure and toolchain before reuse."""
import json

from group_runner import work, audit, evidence, oracle
import samples


def sweep(module):
    audit_cache = work/(module+'-audit.json')
    if audit_cache.is_file():
        saved = json.loads(audit_cache.read_text())
        key = samples.inputs(module,work,oracle,
                             saved.get('command',''))
        if saved['compiler_pin']!=evidence['compiler_pin'] or saved['inputs']!=key:
            audit_cache.unlink()
    audit(module)
    step = evidence['rungs']['2'][-1]
    if audit_cache.is_file() and not step.get('reused'):
        saved = json.loads(audit_cache.read_text())
        saved['command'] = step['command']
        audit_cache.write_text(json.dumps(saved))
