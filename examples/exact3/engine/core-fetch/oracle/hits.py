"""Log first calls in a scratch copy of emitted C while replaying committed K tests."""
import os
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory

from join import joined, diagnostic
from sweep import frames


def mark(source, names):
    found = set()

    def insert(match):
        name = match[1]
        if name not in names:
            return match[0]
        found.add(name)
        return match[0] + '\n    static int hit; if (!hit) {hit=1; puts("' + name + '");}'

    pattern = r'(?m)^(?:static )?uint32_t laser_(\w+)\([^\n]*\) \{'
    marked = re.sub(pattern, insert, source)
    assert found == names, names - found
    return '#include <stdio.h>\n' + marked


def check(work, native):
    names = set()
    for path in Path('.').glob('*.lsrk'):
        if (path.stem == 'failure') == native:
            names.update(re.findall(r'(?m)^(?:pub )?fn (\w+)\(', path.read_text()))

    tests = sorted(Path('oracle/probes').glob('*.lsrk')) + sorted(Path('oracle/km').glob('*.lsrk'))
    suite = '\n'.join(f.read_text() for f in tests if (f.stem == 'failure') == native)
    if native:
        source = diagnostic()
        driver = '#include "unit.h"\nint main(void) {return 0;}'
    else:
        source = joined() + '\n' + Path('oracle/replay.lsrk').read_text()
        suite += '\n' + Path('oracle/refusal.lsrk').read_text()
        driver = Path('oracle/sweep.c').read_text()
    (work/'unit.lsrk').write_text(source + '\n' + suite)
    target = ['--target=native64'] if native else []
    subprocess.run([os.environ['LASER'], 'build', 'unit.lsrk', '--dev', '--lean',
                    '--force-all-checks', '--emit-abi', 'abi', '--static-lib', 'libunit.a', *target],
                   cwd=work, stdout=subprocess.DEVNULL, check=True)
    (work/'marked.c').write_text(mark((work/'abi/unit.c').read_text(), names))

    cases = re.findall(r'(?m)^pub fn (test_fetch_\w+)\(', suite)
    checks = '\n'.join(f'if (laser_{name}(&ok) || !ok) return 1;' for name in cases)
    entry = 'int main(void) {'
    (work/'driver.c').write_text(driver.replace(entry, entry + 'bool ok=false;\n' + checks + '\n'))
    subprocess.run(['clang', '-Iabi', 'driver.c', 'marked.c', '-lm', '-o', 'run'], cwd=work, check=True)
    result = subprocess.check_output([work/'run'], input=b'' if native else frames(), cwd=work)
    called = set(result.decode().splitlines())
    assert called == names, names - called
    print('diagnostic' if native else 'main', len(called), 'functions reached')


if __name__ == '__main__':
    if not __debug__:
        raise SystemExit('Run the trace with Python assertions enabled')
    target = os.environ.get('CARGO_TARGET_DIR')
    if target:
        Path(target).mkdir(parents=True, exist_ok=True)
    for native in (False, True):
        with TemporaryDirectory(dir=target) as tmp:
            check(Path(tmp).resolve(), native)
