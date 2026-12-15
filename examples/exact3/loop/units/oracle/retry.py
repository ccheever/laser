"""Reproduce the exact timed-out K edits from the original sweep."""
import csv
import hashlib
import shutil
import signal
import json
import os
import re
from pathlib import Path
import subprocess
import sys
import tempfile
import time


def changed(row):
    path = Path(row['file'])
    lines = path.read_text().splitlines(keepends=True)
    i = int(row['line']) - 1
    line = lines[i]
    assert line.strip().startswith(row['source'])
    # The retained source from the timeout identifies the first
    # comparison on the file-and-suffix line.
    if path.name=='copies.lsrk' and i==12:
        assert row['was']=='1' and row['became']=='2'
        assert 'declarations[5*j])==1 and' in line
    elif line.count(row['was']) != 1:
        # A number inside an identifier such as as_u32 is not a token.
        pattern = r'(?<![\w])'+re.escape(row['was'])+r'(?![\w])'
        assert len(re.findall(pattern, line)) == 1, (line, row)
        lines[i] = re.sub(pattern, row['became'], line, count=1)
        return ''.join(lines)
    lines[i] = line.replace(row['was'], row['became'], 1)
    return ''.join(lines)


def digest(code):
    return hashlib.sha256(code.encode()).hexdigest()


def rerun(row, mode, folder):
    name = row['file']
    variant = changed(row)
    if mode == 'warning_order':
        parts = ['warning_order.lsrk']
        prefix = Path('budget.lsrk').read_text().split('fn lo_units_command_cmp')[0]
    else:
        assert mode == 'copies'
        parts = ['catalog.lsrk', 'budget.lsrk', 'copy_keys.lsrk', 'copies.lsrk']
        prefix = ''
    assert name in parts
    source = prefix + ''.join(variant if p == name else Path(p).read_text() for p in parts)
    (folder/'source.lsrk').write_text(source)
    start = time.monotonic()
    subprocess.run([os.environ['LASER'], 'build', 'source.lsrk', '--dev', '--lean',
                    '--target=wasm32', '-o', 'check.wasm'], cwd=folder, check=True, timeout=240)
    p = subprocess.run(['node', 'oracle/'+mode+'.js', folder/'check.wasm', 'oracle/'+mode+'.jsonl'],
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=120)
    assert p.returncode != 0 and 'AssertionError' in p.stdout, p.stdout[-500:]
    diagnostic = p.stdout[p.stdout.index('AssertionError'):].split('\n    at ')[0].strip()
    return dict(file=name,line=row['line'],was=row['was'],became=row['became'],
                sha256=digest(variant),seconds=round(time.monotonic()-start,2),
                diagnostic=diagnostic[:220],result='refused')


# A probe mode reruns the slice check in a copy of the crate. A mutant
# that does not finish within ten times the unchanged run, and at least
# two minutes, is refused as nontermination. Only this process group is
# killed.
PROBES = dict(select_widen='selection', definition_paths='definition', settings_match='settings')


def probe(row, mode, variant=None):
    with tempfile.TemporaryDirectory(dir=os.environ.get('CARGO_TARGET_DIR')) as d:
        copy = Path(d)/'loop'
        shutil.copytree('..', copy, ignore=shutil.ignore_patterns('target', '*-target'))
        if variant is not None:
            (copy/'units'/row['file']).write_text(variant)
        start = time.monotonic()
        p = subprocess.Popen(['bash', 'units/check.sh', mode], cwd=copy, stdout=subprocess.PIPE,
                             stderr=subprocess.STDOUT, text=True, start_new_session=True)
        try:
            out, _ = p.communicate(timeout=row.get('limit'))
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGKILL)
            p.communicate()
            return None, time.monotonic()-start
        return (p.returncode, out), time.monotonic()-start


def bounded(rows, mode):
    result, base = probe({}, mode)
    assert result and result[0] == 0, result
    limit = max(120, 10*base)
    answers = []
    for row in rows:
        variant = changed(row)
        result, seconds = probe(dict(row, limit=limit), mode, variant)
        if result is None:
            diagnostic = f'no completion within {limit:.0f} s; unchanged check finished in {base:.1f} s'
        else:
            code, out = result
            assert code != 0 and 'AssertionError' in out, out[-500:]
            diagnostic = out[out.index('AssertionError'):].split('\n    at ')[0].strip()
        answers.append(dict(file=row['file'], line=row['line'], was=row['was'], became=row['became'],
                            sha256=digest(variant), seconds=round(seconds, 2),
                            diagnostic=diagnostic[:220], result='refused'))
    return answers


def verify(rows, prefix):
    path = Path('oracle',prefix+'retries.json')
    reports = json.loads(path.read_text())
    assert len(rows) == len(reports)
    for row,r in zip(rows,reports):
        assert all(r[k]==row[k] for k in ('file','line','was','became'))
        assert r['sha256']==digest(changed(row))
        assert r['result']=='refused'
        assert 'AssertionError' in r['diagnostic'] or r['diagnostic'].startswith('no completion within ')
    return dict(command='python3 -B oracle/retry.py '+prefix[:-1],refused=len(reports),
                output=str(path))


if __name__ == '__main__':
    key, = sys.argv[1:]
    assert key in ('copies','warning_order',*PROBES)
    with Path('oracle',key+'-kmutate.tsv').open() as stream:
        rows=[r for r in csv.DictReader(stream,delimiter='\t') if r['result'] not in ('refused','SURVIVED')]
    assert rows
    if key in PROBES:
        answers=bounded(rows,PROBES[key])
    else:
        with tempfile.TemporaryDirectory() as d:
            folder=Path(d)
            answers=[rerun(row,key,folder) for row in rows]
    Path('oracle',key+'-retries.json').write_text(json.dumps(answers,indent=2)+'\n')
    print(verify(rows,key+'-'))
