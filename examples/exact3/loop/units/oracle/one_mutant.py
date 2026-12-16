"""Apply one kmutate-style fault (line, was, became) to a copy and run a check there.
usage: one_mutant.py SOURCE_TREE WORK FILE LINE WAS BECAME -- CMD..."""
import shutil, subprocess, sys
from pathlib import Path
tree, work, file, line, was, became = sys.argv[1:7]
cmd = sys.argv[sys.argv.index('--')+1:]
work = Path(work)
if work.exists():
    shutil.rmtree(work)
shutil.copytree(tree, work)
p = work/file
lines = p.read_text().split('\n')
i = int(line)-1
assert lines[i].count(was) >= 1, (lines[i], was)
lines[i] = lines[i].replace(was, became, 1)
p.write_text('\n'.join(lines))
r = subprocess.run(cmd, cwd=work, capture_output=True, text=True)
tail = (r.stdout+r.stderr).strip().splitlines()
print(f'{file}:{line} `{was}` -> `{became}` exit {r.returncode}', '|', next((l for l in tail if 'Error' in l), tail[-1] if tail else ''))
