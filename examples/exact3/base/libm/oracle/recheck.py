"""Replay sampled faults and independent audit substitutions in a temporary crate."""
import csv
from pathlib import Path
import re
import shutil
import subprocess as sp
import sys
import tempfile


def mutations():
    for path in ('oracle/recheck.tsv', 'oracle/intermediates.tsv', 'oracle/round2.tsv'):
        with open(path) as table:
            yield from csv.DictReader(table, delimiter='\t')


def run():
    # Never count a broken harness or a failing clean baseline as a refusal.
    sp.run([sys.executable,'oracle/mutate.py'],check=True,stdout=sp.DEVNULL)
    with tempfile.TemporaryDirectory() as tmp:
        dest = Path(tmp)/'libm'
        shutil.copytree('.',dest)
        for case in mutations():
            file, line = case['file'], int(case['line'])
            if len(sys.argv)>1 and file not in sys.argv[1:]:
                continue
            text = Path(file).read_text().splitlines(keepends=True)
            before, after = case['was'], case['became']
            positions = [m.start() for m in re.finditer(re.escape(before),text[line-1])]
            index = int(case['occurrence'])
            cut = positions[index]
            s = text[line-1]
            text[line-1] = s[:cut]+after+s[cut+len(before):]
            (dest/file).write_text(''.join(text))
            result = sp.run([sys.executable,'oracle/mutate.py'],cwd=dest,
                            text=True,stdout=sp.PIPE,stderr=sp.STDOUT)
            shutil.copyfile(file,dest/file)
            key = f'{file}:{line}:{index} {before} -> {after}'
            if result.returncode not in (1,2,4) or 'Traceback' in result.stdout:
                print('SURVIVED' if not result.returncode else 'ERROR',key,
                      result.stdout[-240:],flush=True)
                yield False
            else:
                print('refused',key,result.returncode,result.stdout.splitlines()[-1][:130],
                      flush=True)
                yield True


if __name__ == '__main__':
    results = list(run())
    print(sum(results),'of',len(results),'refused')
    sys.exit(not results or not all(results))
