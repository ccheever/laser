"""Only a compiled program that disagrees with the oracle counts here."""
import csv
from pathlib import Path
import re
import subprocess


def mutations(work, portable, run, laser):
    errors = []
    refused = []
    for seed in csv.DictReader(Path('oracle/seeds.tsv').read_text().splitlines(), delimiter='\t'):
        before, after = seed['was'], seed['became']
        assert before in portable and before != after
        unit = work/'seed.lsrk'
        unit.write_text(portable.replace(before, after))
        binary = work/'seed.wasm'
        run(laser, 'build', unit, '--target=wasm32', '--dev', '--lean', '-o', binary)
        check = subprocess.run(['node', 'oracle/wasm.js', binary, 'oracle/packets.bin', 'private'],
                               capture_output=True, text=True, timeout=60)
        if not check.returncode or not any(s in check.stderr for s in ('AssertionError', 'RuntimeError')):
            errors.append((seed['behavior'], check.stderr))
        else:
            refused.append(seed['behavior'])
    if errors:
        raise ValueError(errors)
    return refused


def bypass(root, work, reference, trace, run):
    # Compile all seven independent early returns into a scratch copy.
    # The zero-initialized constructors deliberately return a correct image.
    # Their missing K exchanges must still be visible to the check.
    empty = 'Self {pos:0, stack:vec![], locals:vec![], callbacks:vec![]}'
    faults = {'new': empty, 'default': empty, 'equal': 'None', 'equal_items': 'None',
              'step': 'Ok(None)', 'exec': 'Ok(None)', 'run': 'Err(Trap::NoResult)'}
    module = root/'src/machine.rs'
    src = module.read_text()
    for name, answer in faults.items():
        target = re.search(r'\bfn '+name+r'\b[^{]*\{', src[src.index('impl<V, E> Machine'):])
        assert target
        off = src.index('impl<V, E> Machine') + target.end()
        src = src[:off]+f'if std::env::var("SKIP_VM").as_deref()==Ok("{name}") {{return {answer};}}'+src[off:]
    module.write_text(src)
    run('cargo', 'build', '--offline', '--locked', '--release', '--manifest-path', root/'Cargo.toml',
        '--example', 'adapter')
    import os
    exe = Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/adapter'
    refused = []
    for key in ['control', *faults]:
        path = work/(key+'.bin')
        output = run(exe, env=dict(os.environ, VM_TRACE=str(path), SKIP_VM=key))
        agrees = output == reference and path.read_bytes() == trace
        if key == 'control':
            assert agrees
        elif not agrees:
            refused.append(key)
    assert set(refused) == set(faults)
    return refused
