"""Run in an isolated kmutate copy with precomputed three-arm vectors."""
from pathlib import Path
import subprocess,os,sys
from join import join
root=Path.cwd()
if 'event' in sys.argv:
    from queries import event_case
    src=event_case(root,root,(root/'selectors.lsrk').read_text())
else:
    src=join(root,root)+(root/'selected.k').read_text()
(root/'mutant.lsrk').write_text(src)
result=subprocess.run([os.environ['LASER'],'test','mutant.lsrk','--pilot-fuel','200000000','--json'])
raise SystemExit(result.returncode)
