from pathlib import Path
import json


def generated(check):
    dest, mod = check.overlay('bench')
    check.link(dest, mod)
    with mod.open('a') as f:
        f.write(Path('oracle/path.rs').read_text())
        f.write(Path('oracle/generated.rs').read_text())
    log = check.run(check.cargo+['--release','--lib','--','--nocapture','--exact','gate::lo_gate_generated'],
                    cwd=dest, CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS='true',
                    CARGO_TARGET_DIR=str(check.work/'target-bench'))
    result = json.loads(log.split('GATE_GENERATED ')[1].splitlines()[0])
    assert result['calls_each']>=1000000 and min(result.values())>0
    print(result,flush=True)
    return result
