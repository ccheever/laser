"""One independent source edit per case. Require a real test failure."""
from pathlib import Path
import os, subprocess, tempfile
edits = [
    ("digit+%87","digit+%86"),
]
with tempfile.TemporaryDirectory(dir=os.environ['LANE_ROOT']+'/scratch') as tmp:
    path=Path(tmp)/'mut.lsrk'
    src=Path(os.environ["S"]+"/suite.lsrk").read_text()
    for before, after in edits:
        assert src.count(before)==1,before
        path.write_text(src.replace(before,after))
        p=subprocess.run([os.environ['LASER'],'test',str(path),'--target=native64'],capture_output=True,text=True)
        msg=p.stdout+p.stderr
        print(before, p.returncode, msg[:350],flush=True)
        assert p.returncode and 'test_gd_' in msg,msg
