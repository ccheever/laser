"""Run in an isolated kmutate copy with precomputed three-arm vectors."""
from pathlib import Path
import subprocess,os
from join import join
root=Path.cwd()
src=join(root,root)
(root/'mutant.lsrk').write_text(src+(root/'selected.k').read_text())
result=subprocess.run([os.environ['LASER'],'test','mutant.lsrk','--pilot-fuel','200000000','--json'])
raise SystemExit(result.returncode)
