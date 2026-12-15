import os,shutil,subprocess,csv
from pathlib import Path
from replay import checked,vectors
def stage(root,work):
    case=work/'faults'
    case.mkdir(exist_ok=True)
    for path in ('sources.txt','oracle/mutant.py','oracle/join.py','vendor/base/text.lsrk',*(root/'sources.txt').read_text().splitlines()):
        (case/path).parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(root/path,case/path)
    (case/'selected.k').write_text(vectors(root)+checked(work,[
        'modal.0','match-vocab.0','refusal7.4','counter.0','prop-types.0','enum-prop.0','gated-frame.0','send-in-branch.0','refusal3.4','refusal0.4','nested.2','choice.0','update.0','prop-sharing.3','device-facts.2','gate.0',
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
        with (work/(name+'.tsv')).open() as source:
            cases=[{k:r[k] for k in ('line','was','became','result')} for r in csv.DictReader(source,delimiter='\t')]
        refused=sum(c['result']=='refused' for c in cases)
        assert len(cases)==3 and (proc.returncode!=0 or refused==3)
        result.append(dict(rung=2,name='audit_'+name,command=' '.join(cmd[:-1]+['$WORK/'+name+'.tsv']),
                           code=proc.returncode,seeded=len(cases),refused=refused,cases=cases))
    return result

if __name__=='__main__':
    audit(Path.cwd(),Path(os.environ['TMPDIR']))
