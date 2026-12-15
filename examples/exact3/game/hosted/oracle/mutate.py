from pathlib import Path
import os,sys,subprocess
def refuse(laser,work,code,edges,seeds):
    for i,(before,after) in enumerate(seeds):
        assert before in code,before
        name='mutant'+str(i)+'.lsrk'
        (work/name).write_text(code.replace(before,after,1)+'\n'+edges)
        p=subprocess.run([laser,'test',name],cwd=work,capture_output=True,text=True)
        output=p.stdout+p.stderr
        (work/(name+'.log')).write_text(output)
        if not p.returncode or '3-arm' not in output:
            raise RuntimeError((before,after,output[-600:]))
    return len(seeds)
