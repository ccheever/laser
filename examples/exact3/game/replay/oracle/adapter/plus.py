"""Relink the generated comparison against the audit's leading-plus mutant."""
import hashlib
import os
from pathlib import Path


def check_plus(s, r, run, deps, evidence):
    old = 'if data[i]==43: hi=0'
    new = 'if false: hi=0'
    assert f'token\t{old}\t{new}' in Path('oracle/mutations.tsv').read_text().splitlines()
    source = (s/'gr.lsrk').read_text()
    assert source.count(old) == 1
    m = s/'without-plus'
    m.mkdir()
    code = source.replace(old, new)
    (m/'gr.lsrk').write_text(code)
    run(os.environ['LASER'], 'build', m/'gr.lsrk', '--lean', '--release',
        '--static-lib', m/'libgr.a')
    # Same observed binding source, same overlay, same stock reference.
    # Only the native implementation linked into grbindings differs.
    run('rustc', '--edition=2021', '-O', '--crate-name', 'grbindings',
        '--crate-type=rlib', s/'bindings.rs', '-L', m, '-lstatic=gr',
        '--out-dir', m, cwd=r)
    args = ['rustc', '--edition=2021', '-O', '-Coverflow-checks=yes', *deps,
            '--extern', f'grbindings={m}/libgrbindings.rlib', '-L', f'dependency={m}']
    run(*args, '--cfg', 'gr_overlay', '--crate-name', 'overlay', '--crate-type=rlib',
        s/'probe-overlay/lib.rs', '-o', m/'liboverlay.rlib', cwd=r)
    run(*args, '--extern', f'reference={s}/libreference.rlib',
        '--extern', f'overlay={m}/liboverlay.rlib', s/'generated.rs', '-o', m/'generated', cwd=r)
    failures = []
    for spelling in ('+b000000', '0b0000+0'):
        run(s/'generated', spelling, cwd=r)
        out = run(m/'generated', spelling, negative=True, cwd=r)
        assert f'from_text input {spelling}' in out and 'E0952' in out, out[-600:]
        failures.append(spelling)
    # Exercise the normal generator, including its existing unhex("+f") edge.
    out = run(m/'generated', negative=True, cwd=r)
    assert 'token unhex "+f"' in out and 'E0952' in out, out[-600:]
    evidence['generated_plus_control'] = dict(
        mutant_sha256=hashlib.sha256(code.encode()).hexdigest(),
        from_text=failures, unhex='+f', refusal='E0952')
    print('generated comparison rejected leading-plus mutation', flush=True)
