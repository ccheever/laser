import json,subprocess

def refuse(work,laser,module,rows,tests):
    source=module.read_text()
    faults=[('chain','bun<2','bun<3'),('evidence','summary==1 or','summary==4 or'),('steps','c==35','c==34'),('relative','text[0]==47','text[0]!=47'),('directory','workspace"','workspacE"'),('count','total+=count.value','total+=0')]
    refused=[]
    for op,before,after in faults:
        selected=[r for r in rows if r[0]==op]
        assert before in source and selected
        (work/'mutant.lsrk').write_text(source.replace(before,after,1)+'\n'+tests(selected))
        p=subprocess.run([laser,'test','mutant.lsrk','--json'],cwd=work,text=True,stdout=subprocess.PIPE)
        report=json.loads(p.stdout)
        assert p.returncode==1 and report['failed'] and not report['entry_errors'],report
        refused.append([op,before,after,report['failed']])
    return refused
