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
    shutil.copyfile(source / 'entries.rs', work / 'entries.rs')
    (work / 'adapter').mkdir()
    for name in ['code.rs', 'queries.rs', 'tables.rs']:
        dest = {'code.rs': 'adapter/mod.rs', 'tables.rs': 'adapter/tables.rs'}.get(name, name)
        shutil.copyfile(source / 'adapter' / name, work / dest)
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
        trace = '32 | (1u64 << (6 + op))' if name == 'cp_bytecode' else str(bit)
        abi = abi[:start] + skip + abi[start:end] + f'crate::enter({trace});\n' + abi[end:]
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

    # Require the exact public surface, excluding the internal helpers
    # for projection, allocation and dispatch that have no Rust counterpart.
    public = set()
    for file in ['code.rs', 'queries.rs']:
        text = (source / 'adapter' / file).read_text()
        public.update(re.findall(r'^ *pub(?:\(.*?\))? fn (\w+)', text, re.M))
    public -= {'call', 'run', 'try_invoke'}
    lines = run(2, './probe', '256').splitlines()
    calls = {name: int(mask) for name, mask in re.findall(r'^entry (\w+) (\d+)$', '\n'.join(lines), re.M)}
    if calls.keys() != public or len(calls) != len(lines):
        raise RuntimeError(f'adapter probe coverage mismatch: {public ^ calls.keys()}')
    records[-1]['adapter_calls'] = calls

    def reject_fallback(cmd, name, kind):
        proc = subprocess.run(cmd, cwd=work, capture_output=True, text=True, timeout=30)
        refused = proc.returncode != 0 and f'missing K call for {name}' in proc.stderr
        records.append(dict(command=' '.join(cmd), cwd='$BUILD', bypass=name, kind=kind,
                            refused=refused, exit=proc.returncode))
        if not refused:
            raise RuntimeError(f'{name} stock fallback was not detected: {proc.stderr[-300:]}')

    for name in sorted(calls):
        reject_fallback(['./probe', '256', name], name, 'stock call')
    print('Stock substitutions refused:', len(calls), flush=True)

    # Reproduce the audit edit in the adapter itself as a separate build.
    path = work / 'queries.rs'
    original = path.read_text()
    if original.count('call(p, 24).0') != 1:
        raise RuntimeError('missing needs_dialogs seed')
    try:
        path.write_text(original.replace('call(p, 24).0', 'exact_core_plan::needs_dialogs(p)'))
        run(2, 'rustc', '--edition=2021', '-Adead_code', *args, 'probe.rs',
            '-Lnative=abi', '-lstatic=cpbc', '-o', 'fallback', seed_adapter='needs_dialogs')
        reject_fallback(['./fallback', '256'], 'needs_dialogs', 'adapter body')
    finally:
        path.write_text(original)
