"""Replay boundary cases discovered in the independent source sweeps."""
from pathlib import Path
import os
import tempfile
import json
import subprocess
import seams
import links

def confirm():
    rejected=[]
    for old,new in [('requires s.count<=5 and s.used<=data.len','requires s.count<5 and s.used<=data.len'),
                    ('requires s.count<=5 and s.used<=data.len','requires s.count<=5 and s.used<data.len'),
                    ('if job.op!=1 and job.op!=22 and job.op!=41:', 'if false:')]:
        with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
            work=Path(d)
            code=seams.small(journal_only=True)
            links.stage(code,work)
            source=work/'name_ops.lsrk'
            raw=source.read_text()
            assert raw.count(old)==1
            source.write_text(raw.replace(old,new))
            (work/'portable.lsrk').write_text(code)
            import re
            names=re.findall(r'^pub fn (test_fh_\w+)\(',code,re.M)
            (work/'tests.json').write_text(json.dumps(names))
            seams.invoke(work,os.environ['LASER'],'build','portable.lsrk','--release','--lean','--target=wasm32')
            result=subprocess.run(['node',Path('oracle/portable.cjs').resolve()],cwd=work,text=True,capture_output=True)
            assert result.returncode and 'AssertionError' in result.stderr and 'test_fh_journal_' in result.stderr,result.stderr
            rejected.append(new)
    return rejected

if __name__=='__main__':print(confirm())
