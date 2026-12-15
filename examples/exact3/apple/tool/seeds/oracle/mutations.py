from bootstrap import w
import subprocess,os,json
from pathlib import Path

def mutations():
    env=dict(os.environ,SEED_TYPES=str(Path('../types.lsrk').resolve()))
    result={}
    for source in Path('order').read_text().splitlines():
        output=w/(source+'.tsv')
        count='5'
        cmd=['kmutate',source,'--root','.','--max',count,'--out',output,'--run','python3 -B oracle/mutant.py']
        with (w/(source+'.log')).open('w') as log:
            r=subprocess.run(cmd,env=env,stdout=log,stderr=subprocess.STDOUT)
        if not output.exists(): raise ValueError((w/(source+'.log')).read_text()[-900:])
        result[source]=dict(exit=r.returncode,report=output.read_text().splitlines())
        print(source,result[source],flush=True)
        (w/'mutations.json').write_text(json.dumps(result,indent=2))
    return result
if __name__=='__main__': mutations()
