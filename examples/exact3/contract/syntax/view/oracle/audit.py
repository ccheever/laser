"""The two independent audit faults must each fail the small trial too."""
from pathlib import Path
import os, shutil, subprocess, sys
root=Path(__file__).resolve().parents[1]
work=Path(os.environ['VIEW_WORK'])
for label,name,before,after,operation in [
    ('M4','view','if role<id: id=role','if role!=CS_NONE and (id==CS_NONE or role>id): id=role',20),
    ('M5','api','while hi>value.text.start and text[hi-1]==47:',
        'while hi>value.text.start+1 and text[hi-1]==47:',30),
]:
    filename=name+'.lsrk'
    dest=work/label
    shutil.copytree(root,dest)
    shutil.copyfile(root/filename,work/filename)
    source=dest/filename
    code=source.read_text()
    assert code.count(before)==1
    source.write_text(code.replace(before,after))
    run=subprocess.run([sys.executable,'-B','oracle/trial.py'],cwd=dest,
        env=dict(os.environ,VIEW_FILE=filename))
    log=work/(name+'.changed.log')
    assert run.returncode!=0 and f'FAIL test_cs_view_op{operation}_' in log.read_text(),label
    log.rename(work/(label+'.log'))
    print(label,'refused')
