"""Positive control and independent negative controls at each generated ABI entry."""
from pathlib import Path
import re
import shutil
import subprocess

ENTRIES = ('cp_scan_walk', 'cp_literal', 'cp_valid_guard_flow', 'cp_guard_call',
           'cp_command_replies', 'cp_bytecode')


def probe(work, run, args, records):
    source = Path('oracle')
    shutil.copyfile(source / 'probe.rs', work / 'probe.rs')
    (work / 'code').mkdir()
    for name in ['code.rs', 'queries.rs', 'tables.rs']:
        dest = work / 'code' if name == 'tables.rs' else work
        shutil.copyfile(source / 'adapter' / name, dest / name)
    abi = (work / 'abi/bytecode.rs').read_text()
    for i, name in enumerate(ENTRIES):
        bit = 1 << i
        marker = re.search(rf'^pub fn {name}\(.*?\{{$', abi, re.M)
        if not marker:
            raise ValueError(f'missing binding for {name}')
        default = '1' if name == 'cp_bytecode' else 'Default::default()'
        skip = f'if crate::mode()=={bit} {{return Ok({default})}}\n'
        if name == 'cp_bytecode':
            skip += 'if crate::mode()==64 {return Ok(3)}\n'
            skip += 'if crate::mode()==128 {return Err(LaserError::BoundsTrap)}\n'
        start = marker.end()
        end = abi.index('Ok(out_ret)', start)
        abi = abi[:start] + skip + abi[start:end] + f'crate::enter({bit});\n' + abi[end:]
    (work / 'bytecode.rs').write_text(abi)
    run(2, 'rustc', '--edition=2021', '-Adead_code', *args, 'probe.rs',
        '-Lnative=abi', '-lstatic=cpbc', '-o', 'probe')
    for mode, marker in [(0, 'all six K entries observed'), (64, 'refusal 64 bounded'),
                         (128, 'refusal 128 bounded')]:
        if marker not in run(2, './probe', str(mode), control=marker):
            raise RuntimeError(marker)
    for i, name in enumerate(ENTRIES):
        cmd = ['./probe', str(1 << i)]
        proc = subprocess.run(cmd, cwd=work, capture_output=True, text=True, timeout=30)
        refused = proc.returncode != 0 and f'bypassed {name}' in proc.stderr
        records.append(dict(command=' '.join(cmd), cwd='$BUILD', bypass=name,
                            refused=refused, exit=proc.returncode))
        if not refused:
            raise RuntimeError(f'{name} bypass was not detected: {proc.stderr[-300:]}')
