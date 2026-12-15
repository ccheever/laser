"""The overlay contains no upstream columns implementation."""
from pathlib import Path
import os
import re
import shutil


def install(s, rust):
    work = s/'overlay'
    if work.exists():
        shutil.rmtree(work)
    shutil.copytree(rust, work, symlinks=True,
                    ignore=shutil.ignore_patterns('target', '.git'))
    crate = work/'layout/columns'
    shutil.rmtree(crate/'src')
    (crate/'src').mkdir()
    for f in Path('oracle/adapter').glob('*.rs'):
        shutil.copyfile(f, (crate if f.stem == 'build' else crate/'src')/f.name)
    stock = (rust/'layout/columns/src/lib.rs').read_text()
    with (crate/'src/lib.rs').open('a') as f:
        f.write(stock[stock.index('#[cfg(test)]'):])
    os.environ.update(COLUMNS_BINDINGS=str(s/'columns.rs'), COLUMNS_LIB=str(s),
                      CARGO_TARGET_DIR=str(s/'bridge-target'))
    return work


def suite(run, s, work, name, ignored):
    args = ['--include-ignored'] if ignored else []
    output = run(3, 'cargo', 'test', '--offline', '--locked', '-p', name,
                 '--no-fail-fast', '--', '--test-threads=2', *args, cwd=work)
    (s/(name+'.log')).write_text(output)
    counts = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored', output)
    passed = sum(int(p) for p, _ in counts)
    assert passed
    print(name, passed)
    return dict(passed=passed, ignored=sum(int(i) for _, i in counts), binaries=len(counts))
