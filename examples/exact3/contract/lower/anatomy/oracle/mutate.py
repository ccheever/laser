"""Run kmutate on the implementation against the checked-in Rust vectors."""
from check import work, src, here, replay
import subprocess
root=work/'mutation'
root.mkdir(parents=True,exist_ok=True)
files=(src/'sources.txt').read_text().split()
for f in files:
    (root/f).write_bytes((src/f).read_bytes())
(root/'test.lsrk').write_text(replay((here/'vectors.tsv').read_text()))
command='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat '+' '.join(files)+' test.lsrk > check.lsrk && "$LASER" test check.lsrk'
for f in files:
    subprocess.run(['kmutate',str(root/f),'--root',root,'--run',command,'--out',work/(f+'.tsv')],check=True)
