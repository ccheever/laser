import os,shutil,subprocess
from pathlib import Path
from replay import checked,vectors
def stage(root,work):
    case=work/'faults'
    case.mkdir(exist_ok=True)
    for path in ('sources.txt','oracle/mutant.py','oracle/join.py','vendor/base/text.lsrk',*(root/'sources.txt').read_text().splitlines()):
        (case/path).parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(root/path,case/path)
    (case/'selected.k').write_text(vectors(root)+checked(work,[
        'counter.0','prop-types.0','enum-prop.0','gated-frame.0','send-in-branch.0','refusal3.4','refusal0.4','nested.2','choice.0','update.0','prop-sharing.3','device-facts.2','gate.0',
        'queue-then.0','tabs.0','slot-in-rows.2','wait-frame.0','match-stmt.0','texts.0']))
    return case

def audit(root,work):
    case=stage(root,work)
    result=[]
    for name in (case/'sources.txt').read_text().splitlines():
        cmd=['kmutate',name,'--root','.','--run','python3 -B oracle/mutant.py','--max','3','--seed','63','--out',str(work/(name+'.tsv'))]
        proc=subprocess.run(cmd,cwd=case,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(name,proc.returncode,proc.stdout[-500:],flush=True)
        (work/(name+'.log')).write_text(proc.stdout)
        if proc.returncode not in (0,1): raise RuntimeError(proc.stdout[-500:])
        result.append((name,proc.returncode))
    return result

if __name__=='__main__':
    audit(Path.cwd(),Path(os.environ['TMPDIR']))
