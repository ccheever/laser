"""Join the three open parity checks with the production drawing implementation."""
from pathlib import Path
import tempfile, os, re, shutil, subprocess

root=Path(__file__).resolve().parents[1]
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as folder:
    out=Path(folder)
    for path in (root/'vendor/base/006').glob('*.lsrk'):
        shutil.copy(path,out)
    shutil.copy(root.parent/'types.lsrk',out)
    shutil.copy(root.parent/'shared/file_map.lsrk',out)
    src='\n'.join((root/f).read_text() for f in (root/'order').read_text().splitlines())
    src='\n'.join(re.findall('^from .*',src,re.M))+'\n'+re.sub('^from .*\n','',src,flags=re.M)
    tests='\n'.join(f.read_text() for f in sorted((root/'repro').glob('*.lsrk')))
    path=out/'draw_limits.lsrk'
    path.write_text(src+'\n'+tests)
    raise SystemExit(subprocess.run([os.environ['LASER'],'test',path,'--json']).returncode)
