"""Test mutations against the stored vectors without a Rust checkout."""
from check import work, src, here, replay
from assembly import stage
import subprocess, sys

root=work/'mutation'
root.mkdir(parents=True,exist_ok=True)
files=(src/'sources.txt').read_text().split()
for f in files:
    (root/f).write_bytes((src/f).read_bytes())
body='\n'.join((root/f).read_text() for f in files)
joined=stage(root,body)
assert joined.endswith(body)
(root/'prefix.lsrk').write_text(joined[:-len(body)])
(root/'test.lsrk').write_text(replay((here/'vectors.tsv').read_text()))
command='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat prefix.lsrk '+' '.join(files)+' test.lsrk > check.lsrk && "$LASER" test check.lsrk'
for f in sys.argv[1:] or files:
    assert f in files
    subprocess.run(['kmutate',str(root/f),'--root',root,'--run',command,'--out',work/(f+'.tsv')],check=True)
