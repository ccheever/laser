"""Challenge the reverse directory's two preconditions at the raw ABI."""
import shutil
import subprocess
import tempfile
from pathlib import Path

from run import joined, laser, root, run, work

src = joined()
guard = 'requires rows.len>0 and block.len>=2'
assert src.count(guard) == 1
for changed in (False, True):
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        d = Path(tmp)
        shutil.copyfile('rows.lsrk', d/'rows.lsrk')
        shutil.copyfile(root/'contract.rs', d/'main.rs')
        text = src.replace(guard, guard.replace(' and ', ' or ')) if changed else src
        (d/'ps.lsrk').write_text(text)
        run(laser, 'build', 'ps.lsrk', '--release', '--lean', '--emit-abi', 'abi',
            '--static-lib', 'libps.a', cwd=d)
        shutil.copyfile(d/'abi/ps.rs', d/'ps.rs')
        run('rustc', '--edition', '2021', 'main.rs', '-L', '.', '-lstatic=ps', '-o', 'probe', cwd=d)
        probe = subprocess.run(['./probe'], cwd=d, capture_output=True, text=True)
        if changed:
            assert probe.returncode == 101 and 'left: Ok(1)' in probe.stderr and \
                'right: Err(ContractViolation)' in probe.stderr, probe
            print('Weakened guard refused on the missing block')
        else:
            assert probe.returncode == 0, probe
            print('Clean insertion and both contract violations matched')
