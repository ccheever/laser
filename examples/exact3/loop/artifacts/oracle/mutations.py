from quick import quick
import json, subprocess

def refuse(work,laser,module,rows,tests):
    source=module.read_text()
    faults=[
        ('chain','bun<2','bun<3'),
        ('evidence','summary==1 or','summary==4 or'),
        ('evidence','--lib --test --tests','--lib --test --xxxxx'),
        ('evidence','if not lo_artifacts_bun','if lo_artifacts_bun'),
        ('steps','c==35','c==34'),
        ('relative','text[0]==47','text[0]!=47'),
        ('directory','workspace"','workspacE"'),
        ('count','total+=count.value','total+=0'),
        ('parse','if run: rows[5]=1','if run: rows[5]=0'),
        ('key','s: b"null"','s: b"none"'),
        ('policy','if warm: undeclared=false','if warm: undeclared=true'),
        ('option','word[flag.len]==61','word[flag.len]!=61')
    ]
    refused=[]
    assert quick(source).returncode==0
    for op,before,after in faults:
        assert before in source and any(r[0]==op for r in rows)
        mutant = source.replace(before,after,1)
        result=quick(mutant)
        assert result.returncode==1 and 'AssertionError' in result.stderr,(op,result.stderr[:400])
        refused.append([op,before,after,int(result.stderr.split()[0])])
    return refused
