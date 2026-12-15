"""Repeat exact one-line changes found by kmutate on the expanded suite."""
from pathlib import Path
import subprocess
import re


def replace_line(source, file, line, old, new):
    body = Path(file).read_text()
    assert source.count(body) == 1, file
    rows = body.splitlines(keepends=True)
    index = int(line) - 1
    assert rows[index].strip() == old and old != new, (file, line, old)
    rows[index] = rows[index].replace(old, new)
    return source.replace(body, ''.join(rows))


def repeat(work, laser, source, tests, records):
    directory = work / 'challenges'
    directory.mkdir()
    expected = tests.count('pub fn test_cp_bytecode_')
    build = ['build', 'repeat.lsrk', '--dev', '--target=wasm32', '--lean', '-o', 'repeat.wasm']
    runner = ['node', str(Path.cwd() / 'oracle/wasm.js'), 'repeat.wasm', str(expected)]
    control = ('unchanged', '0', '', '')
    changes = [row.split('\t') for row in Path('oracle/recheck.tsv').read_text().splitlines()]
    failed = []
    for file, line, old, new in [control, *changes]:
        text = replace_line(source, file, line, old, new) if old else source
        (directory / 'repeat.lsrk').write_text(text + tests)
        record = dict(file=file, line=int(line), cwd='$BUILD/challenges',
                      build='$LASER ' + ' '.join(build),
                      command='node $PORT/oracle/wasm.js repeat.wasm ' + str(expected))
        records.append(record)
        if old:
            record.update(seed=old, replacement=new)
        result = subprocess.run([laser, *build], cwd=directory, capture_output=True, text=True)
        record['build_exit'] = result.returncode
        if result.returncode:
            record['error'] = result.stderr[-600:]
            raise RuntimeError(record)
        run = subprocess.run(runner, cwd=directory, capture_output=True, text=True, timeout=60)
        match = re.search(r'(\d+)/(\d+) passed', run.stdout)
        if not match or int(match[2]) != expected:
            raise RuntimeError((file, line, run.stdout[-400:], run.stderr[-400:]))
        record.update(exit=run.returncode, passed=int(match[1]), total=expected)
        if not old:
            if run.returncode or int(match[1]) != expected:
                raise RuntimeError(run.stdout)
            continue
        record['refused'] = run.returncode == 1 and int(match[1]) < expected
        if not record['refused']:
            failed.append((file, line, new))
        print('recheck', file, line, record['refused'], flush=True)
    if failed:
        raise RuntimeError(failed)
