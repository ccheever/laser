"""Test mutations against the stored vectors without a Rust checkout."""
from check import work, src, here, replay
from assembly import stage
import re, subprocess, sys

root=work/'mutation'
root.mkdir(parents=True,exist_ok=True)
files=(src/'sources.txt').read_text().split()
for f in files:
    (root/f).write_bytes((src/f).read_bytes())
body='\n'.join((root/f).read_text() for f in files)
joined=stage(root,body)
stripped=re.sub(r'^from .+', '', body, flags=re.M)
assert joined.endswith(stripped)
(root/'prefix.lsrk').write_text(joined[:-len(stripped)])
for f in files:
    path=root/f
    path.write_text(re.sub(r'^from .+', '', path.read_text(), flags=re.M))
checks=replay((here/'vectors.tsv').read_text())
for extra in ['misuse.lsrk','part_test.lsrk','component_test.lsrk']:
    checks+=(here/extra).read_text()
(root/'test.lsrk').write_text(checks)
command='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat prefix.lsrk '+' '.join(files)+' test.lsrk > check.lsrk && "$LASER" test check.lsrk'
for f in sys.argv[1:] or files:
    assert f in files
    subprocess.run(['kmutate',str(root/f),'--root',root,'--run',command,'--out',work/(f+'.tsv')],check=True)
