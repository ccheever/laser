"""Recheck the two original survivors after extending the Rust corpus."""
from pathlib import Path
import os, subprocess, sys, tempfile, shutil

src=Path(__file__).resolve().parents[1]
work=Path(os.environ['CARGO_TARGET_DIR'])/'lower_groups'
work.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(dir=work) as d:
    trial=Path(d)/'trial'
    shutil.copytree(src,trial)
    env=dict(os.environ,TMPDIR=d,CG_LEAD=str(src.parent),CG_MUTANT='value.lsrk')
    def replay(label):
        p=subprocess.run([sys.executable,'-B','oracle/sample.py'],cwd=trial,
                         env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/(label+'.log')).write_text(p.stdout)
        return p
    assert replay('before').returncode==0
    for name,line,op in [('value.lsrk',35,37),('grouped.lsrk',26,44)]:
        path=trial/name
        original=path.read_text()
        lines=original.splitlines(keepends=True)
        assert lines[line-1].strip()=='if attrs==CL_NONE: return false'
        lines[line-1]=lines[line-1].replace('false','true')
        path.write_text(''.join(lines))
        result=replay('survivor-'+str(op))
        assert result.returncode and f'op {op} case ' in result.stdout
        print(name,line,'refused by operation',op,flush=True)
        path.write_text(original)
