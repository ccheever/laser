"""Instrument only the scratch bindings. A bypass returns before the FFI call."""
import re
from adapter.rom import rom, string, tables


def generate(work, oracle, driver, run):
    adapter = oracle / 'adapter'
    names = set()
    for module in ('identity', 'error', 'warning_rank', 'style_names'):
        text = (adapter / (module + '.rs')).read_text()
        names.update(re.findall(r'cl_ffi::(cl_\w+)', text))
        if module == 'style_names':
            text += tables()
        if module == 'error':
            text += 'pub const OPERAND_LIMIT: &str = ' + string(rom('CL_OPERAND_LIMIT')) + ';\n'
        (work / ('candidate_' + module + '.rs')).write_text('use crate::cl_ffi;\n' + text)
    abi = (work / 'abi/lower.rs').read_text()
    keys = sorted(names)
    for index, name in enumerate(keys):
        call = '    let st = unsafe { laser_' + name + '('
        assert abi.count(call) == 1, name
        abi = abi.replace(call, f'''    if crate::skip({index}) {{
        eprintln!("bypass {name}");
        return Ok(Default::default());
    }}
{call}''')
        end = abi.index('LaserError::from_status(st)?;', abi.index(call))
        abi = abi[:end] + f'crate::called({index});\n    ' + abi[end:]
    (work / 'instrumented.rs').write_text(abi + f'pub const ENTRIES: usize = {len(keys)};\n')
    driver('generate', '-L', work, '-l', 'static=lower')
    control = run('./generate', log='generated').stdout
    print(control, flush=True)
    samples = int(re.search(r'(\d+) generated cases', control).group(1))
    invalid = int(re.search(r'(\d+) invalid byte cases', control).group(1))
    assert samples >= 1_000_000 and invalid and keys
    for index, name in enumerate(keys):
        p = run('./generate', str(index), success=False, log='skip_' + name)
        if not (p.returncode and 'bypass ' + name in p.stdout and 'panicked at' in p.stdout):
            raise AssertionError((name, p.returncode, p.stdout[-500:]))
    print(len(keys), 'adapter bypasses refused', flush=True)
    return dict(command='./generate', samples=samples, invalid_utf8=invalid,
                seed="0x108111161245", skipped_entries_refused=keys)
