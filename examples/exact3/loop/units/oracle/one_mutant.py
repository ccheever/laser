"""Apply one kmutate-style fault (line, was, became) to a copy and run a check there.
usage: one_mutant.py SOURCE_TREE WORK FILE LINE WAS BECAME [--nth K] -- CMD...
--nth K changes the K-th occurrence of WAS on the line (default 1). kmutate
does not say which occurrence a row seeded, so a reason names the one it
reproduces."""
import shutil, subprocess, sys
from pathlib import Path
tree, work, file, line, was, became = sys.argv[1:7]
head = sys.argv[7:sys.argv.index('--')]
nth = int(head[head.index('--nth')+1]) if '--nth' in head else 1
cmd = sys.argv[sys.argv.index('--')+1:]
work = Path(work)
if work.exists():
    shutil.rmtree(work)
shutil.copytree(tree, work)
p = work/file
lines = p.read_text().split('\n')
i = int(line)-1
at = -1
for _ in range(nth):
    at = lines[i].find(was, at+1)
    assert at >= 0, (lines[i], was, nth)
lines[i] = lines[i][:at] + became + lines[i][at+len(was):]
p.write_text('\n'.join(lines))
r = subprocess.run(cmd, cwd=work, capture_output=True, text=True)
tail = (r.stdout+r.stderr).strip().splitlines()
print(f'{file}:{line} `{was}` -> `{became}` (occurrence {nth}) exit {r.returncode}', '|', next((l for l in tail if 'Error' in l), tail[-1] if tail else ''))
