"""Mutate individual source files in a minimal copy of the parent join."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(1, str(Path.cwd() / 'oracle'))
from sources import body, tests
from mutations import EDITS

LASER = os.environ['LASER']
TARGET = Path(os.environ['CARGO_TARGET_DIR'])
EXTRA = {
    'new_charge': ('if status==0: s.entries+=1', 'if status==0: s.entries+=2'),
    'zero_limit': ('if available>=floor:', 'if available>floor:'),
    'negative_floor': ('f64_to_bits(leading)|0x8000000000000000', 'f64_to_bits(leading)'),
    'partial_log': ('while undo.len>mark: undo.pop()', 'while undo.len<mark: undo.pop()'),
    'growth_receipt': ('s.entries=next.entries\n\t\tlet trimmed=', 's.entries=0\n\t\tlet trimmed='),
    'measurement_debt': ('s.rollback_work=prior\n\t\t\treturn 6', 's.rollback_work=0x42\n\t\t\treturn 6'),
    'spread_debt': ('s.rollback_work=prior\n\t\t\t\treturn 6', 's.rollback_work=0x42\n\t\t\t\treturn 6'),
    'wide_edit': ('op==20 or op==34', 'op==34'),
    'wide_preview': ('if msg[1]>as_u64(CP_MISS): return 8', 'if false: return 8'),
    'ordered_span': ('|as_u64(span.count)', '|as_u64(span.first)'),
    'debug_offset': ('offsets[3]=view.sums', 'offsets[3]=view.rows'),
    'debug_row': ('result_words[0]=height.height_bits', 'result_words[0]=height.generation'),
    'ticket': ('if request.waiting:', 'if not request.waiting:'),
    'answer': ('ticket[0]=0xffffffff', 'ticket[0]=old'),
    'observe': ('counter[0]=work.entries', 'counter[0]=delta'),
    'reservation': ('return plan.base', 'return plan.end'),
}


def replay(source, name='clean'):
    with tempfile.TemporaryDirectory(dir=TARGET) as tmp:
        path = Path(tmp)
        (path/'run.lsrk').write_text(source)
        n = len(re.findall('^pub fn test_', source, re.M))
        build = [LASER, 'build', 'run.lsrk', '--dev', '--lean', '--target=wasm32', '-o', 'test.wasm']
        result = subprocess.run(build, cwd=tmp, capture_output=True, text=True)
        if result.returncode:
            raise RuntimeError((name, result.stdout[-500:], result.stderr[-500:]))
        node = ['node', Path('oracle/wasm.js').resolve(), 'test.wasm', '--suite', 'run.lsrk', str(n)]
        result = subprocess.run(node, cwd=tmp, capture_output=True, text=True, timeout=30)
        if not result.returncode:
            if f'{n}/{n} passed' not in result.stdout:
                raise ValueError(result.stdout)
            return 'accepted'
        if 'wasm status' in result.stderr or 'RuntimeError:' in result.stderr:
            return 'refused'
        raise RuntimeError((name, result.stderr[-500:]))


def files():
    paths = [*Path('index').glob('*.lsrk'), Path('types.lsrk'), Path('vendor/base/text.lsrk'),
             Path('shared/index_types.lsrk'), Path('shared/index_views.lsrk')]
    for name in ('trace.py', 'schema.py', 'owner_replay.py', 'scalar.py', 'mutations.py',
                 'vectors.tsv', 'private.lsrk', 'replay.lsrk', 'wasm.js'):
        paths.append(Path('oracle', name))
    for name in ('sources.py','sweep.py','loans_test.lsrk','charges.tsv','refusal.lsrk'):
        paths.append(Path('index/oracle', name))
    return sorted(paths)


def digest():
    h = hashlib.sha256(subprocess.check_output([LASER, '--version']))
    h.update(hashlib.sha256(Path(LASER).read_bytes()).digest())
    for f in files():
        h.update(str(f).encode()+b'\0'+hashlib.sha256(f.read_bytes()).digest())
    return h.hexdigest()


def seeded(source):
    def check(edit):
        name, (old, new) = edit
        if source.count(old) != 1:
            raise ValueError((name, source.count(old)))
        try:
            status = replay(source.replace(old,new),name)
        except Exception as error:
            print(error, flush=True)
            status = 'error'
        print(name, status, flush=True)
        return name, status
    with ThreadPoolExecutor(max_workers=2) as pool:
        result = dict(pool.map(check, {**EXTRA, **EDITS}.items()))
    return result


def sweep():
    with tempfile.TemporaryDirectory(dir=TARGET) as tmp:
        root = Path(tmp)/'input'
        for path in files():
            (root/path.parent).mkdir(exist_ok=True, parents=True)
            shutil.copy(path, root/path)
        results = []
        for path in sorted(root.glob('index/*.lsrk')):
            output = Path(tmp)/'fault.tsv'
            command = 'python3 -B index/oracle/sweep.py replay'
            if 'LANE_ROOT' in os.environ:
                command = '. "$LANE_ROOT/lane-env.sh" && ' + command
            result = subprocess.run(['kmutate', path, '--root', root, '--jobs', '2', '--max', '4',
                            '--run', command, '--out', output])
            if result.returncode not in (0, 1) or not output.exists():
                raise RuntimeError(f'kmutate failed on {path.name}')
            with output.open() as f:
                for row in csv.DictReader(f,delimiter='\t'):
                    row['file'] = path.name
                    results.append(row)
            output.unlink()
        return results


def run():
    key = digest()
    source = body(True) + tests()[0]
    assert replay(source) == 'accepted'
    results = dict(sha256=key, command='python3 -B index/oracle/sweep.py', files=[str(p) for p in files()])
    results['kmutate'] = sweep()
    print('summary', [(r['file'],r['line'],r['result']) for r in results['kmutate'] if r['result']!='refused'], flush=True)
    results['seeds'] = seeded(source)
    if key != digest():
        raise ValueError('inputs changed during sweep')
    Path('index/oracle/faults.json').write_text(json.dumps(results, indent=2)+'\n')


if __name__ == '__main__':
    if sys.argv[1:] == ['replay']:
        sys.exit(int(replay(body(True)+tests()[0]) != 'accepted'))
    run()
