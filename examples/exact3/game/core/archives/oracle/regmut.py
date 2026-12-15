"""Faults that only a provider-level driver can refuse: a root that opens or a
store read that is made or skipped. For each, build the joined K with the
fault, a K-backed exact_game_core against it, and oracle/regressions.rs, and
require stdout to differ from the unmodified Rust's regressions.log. Run in
the check directory after paired.sh."""
import os
import subprocess
from pathlib import Path

out = Path(os.environ['out'])
here = Path(os.environ['AR_DIR']) / 'oracle'
debug = Path(os.environ['CARGO_TARGET_DIR']) / 'debug'
faults = [
    # A 16-byte delta header still names its attempt; later reads go ahead.
    ('\tif blob.len<16: return false', '\tif blob.len<=16: return false'),
    # Resource storage tags past 2 refuse the root when it is opened.
    ('\t\t\t\tif r.code!=0 or tag>2: return GC_AR_BAD', '\t\t\t\tif r.code!=0 and tag>2: return GC_AR_BAD'),
    ('\t\t\t\tif r.code!=0 or tag>2: return GC_AR_BAD', '\t\t\t\tif r.code!=0 or tag>3: return GC_AR_BAD'),
    ('\t\t\t\tif r.code!=0 or tag>2: return GC_AR_BAD', '\t\t\t\tif false: return GC_AR_BAD'),
    ('\tif blob.len<16: return false', '\tif blob.len<17: return false'),
    # A short live loan must be reported, not written through: 20,000
    # distinct attempts outgrow the host's first loan.
    ('\t\t\t\tif words==GD_NONE: return GC_AR_FULL', '\t\t\t\tif false: return GC_AR_FULL'),
]
archive = (out / 'archive.lsrk').read_text()
deps = (out / 'libs').read_text().splitlines()
externs = (out / 'paired/externs').read_text().splitlines()
expected = (out / 'regressions.log').read_bytes()
for i, (old, new) in enumerate(faults):
    assert archive.count(old) == 1, old
    d = out / f'regmut{i}'
    d.mkdir()
    (d / 'archive.lsrk').write_text(archive.replace(old, new))
    subprocess.run([os.environ['LASER'], 'build', 'archive.lsrk', '--release', '--target=native64',
                    '--static-lib', 'libarchive.a'], cwd=d, check=True, stdout=subprocess.DEVNULL,
                   timeout=1800)
    subprocess.run(['rustc', '--edition', '2021', '--crate-name', 'exact_game_core',
                    '--crate-type=rlib', '-Lnative=' + str(d), *deps, *externs,
                    'integrated/game/core/src/lib.rs', '-o', str(d / 'libexact_game_core.rlib')],
                   cwd=out / 'paired', check=True, timeout=1800,
                   env={**os.environ, 'CARGO_PKG_NAME': 'exact-game-core',
                        'GC_ABI': str(out / 'abi/archive.rs')})
    subprocess.run(['rustc', '--edition', '2021', *deps,
                    '--extern', 'exact_game_core=' + str(d / 'libexact_game_core.rlib'),
                    '--extern', 'exact_game_durable=' + str(debug / 'libexact_game_durable.rlib'),
                    '--extern', 'exact_game_drift=' + str(debug / 'libexact_game_drift.rlib'),
                    '-Lnative=' + str(d), str(here / 'regressions.rs'), '-o', str(d / 'regressions')],
                   check=True, timeout=1800, env={**os.environ, 'CARGO_PKG_NAME': 'exact-game-core'})
    try:
        r = subprocess.run([str(d / 'regressions')], cwd=d, stdout=subprocess.PIPE,
                           stderr=subprocess.DEVNULL, timeout=600)
        got = r.stdout if r.returncode == 0 else None
    except subprocess.TimeoutExpired:
        got = None
    assert got != expected, (old, new)
    print(old.strip(), '=>', new.strip(), 'refused')
