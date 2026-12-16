"""Reproduce the auditors' independent faults against the frozen oracle."""
import re, shutil, subprocess, tempfile
from pathlib import Path

def regressions(root,work,evidence):
    cases=[
        ('cli.lsrk','ends.len==4','ends.len>=4','cli'),
        ('fonts.lsrk','p>=dst.len','p>dst.len','fonts'),
        ('grid.lsrk','n>=4096','n>4096','grid'),
        ('grid.lsrk','(4096-n)','(4097-n)','grid'),
        ('grid.lsrk',' and bits!=0x80000000','','grid'),
        ('vendor/engine/core-layout/math.lsrk','if width!=width:', 'if false:', 'dimensions'),
        ('vendor/engine/core-layout/math.lsrk','v>33554432.0','v>33554436.0','dimensions'),
        ('box_values.lsrk','+0.5<2147483648.0','+0.5<1000000.0','box_values'),
        ('box_values.lsrk','(relative&0x7fffffff)<0x7f800000','(relative&0x7fffffff)<=0x7f800000','box_values'),
    ]
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        copy=Path(tmp)/'port'
        shutil.copytree(root,copy)
        for name,old,new,group in cases:
            original=(root/name).read_text()
            assert original.count(old)==1
            (copy/name).write_text(original.replace(old,new))
            cmd=['./check.sh','fault',group+'.lsrk']
            result=subprocess.run(cmd,cwd=copy,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            (copy/name).write_text(original)
            failure=re.search(r'Error: ((?:laser_)?test_cl_\w+)',result.stdout)
            if result.returncode==0 or not failure:
                raise RuntimeError((name,old,new,result.stdout[-800:]))
            print(name,old,'->',new,'refused by',failure[1])
            evidence['rungs']['2'].append(dict(command=' '.join(cmd),file=name,was=old,became=new,
                exit=result.returncode,refused=True,test=failure[1]))

if __name__=='__main__':
    import os
    regressions(Path.cwd(),Path(os.environ['TMPDIR']),{'rungs':{'2':[]}})
