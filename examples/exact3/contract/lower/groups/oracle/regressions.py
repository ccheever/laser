"""Recheck the two original and four audit survivors after extending the Rust corpus."""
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
    # The auditor's four non-equivalent survivors. Test the new scope
    # stack at the same exclusive end boundary as the old traversal.
    env.pop('CG_MUTANT')
    for label,name,old,new,op in [
        ('D2','disabled.lsrk','while active.len>0','if active.len>0',6),
        ('M3','disabled.lsrk','.finish<=i:', '.finish<i:',6),
        ('M5','inputs.lsrk','c<=90','c<90',9),
        ('M8','inputs.lsrk','cl_g_str(x:, p: cl_g_first(x:, p: j), s: b"switch")',
                            'cl_g_prefix(x:, p: cl_g_first(x:, p: j), s: b"switch")',10),
    ]:
        path=trial/name
        original=path.read_text()
        assert original.count(old)==1
        path.write_text(original.replace(old,new))
        result=replay(label)
        assert result.returncode and f'op {op} case ' in result.stdout,(label,result.stdout[:400])
        if label=='D2':assert 'op 7 case ' in result.stdout
        print(label,name,'refused by operation',op,flush=True)
        path.write_text(original)
