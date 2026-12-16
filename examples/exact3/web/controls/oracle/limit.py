"""Exercise the arm refusal at the largest native slice length."""
import json,os,subprocess
from pathlib import Path
from mutate import definition

def check(work):
    src=Path('facts.lsrk').read_text()
    code='\n'.join('@export_abi\n'+definition(src,n)
                   for n in ['web_control_ancestor','web_control_unconditional'])+'\n'
    before='if parent<0: return false'
    assert code.count(before)==1
    results={}
    for label,body in [('original',code),('dropped_guard',code.replace(before,'if false: return false'))]:
        folder=work/('limit-'+label)
        folder.mkdir(exist_ok=True)
        k=folder/'ancestry.lsrk'
        k.write_text(body)
        archive=folder/'libancestry.a'
        subprocess.run([os.environ['LASER'],'build',k,'--target=native64','--lean','--release',
                        '--emit-abi',folder,'--static-lib',archive],stdout=subprocess.DEVNULL,check=True)
        binary=folder/'limit'
        subprocess.run(['cc','-std=c11','-O2','-I',folder,'oracle/limit.c',archive,'-lm','-o',binary],check=True)
        rows=subprocess.check_output([binary],text=True,timeout=30)
        results[label]=[list(map(int,row.split())) for row in rows.splitlines()]
    want=[[n,armed,int(n==2**32-1 and not armed)] for armed in (0,1) for n in (2**32-2,2**32-1)]
    assert results['original']==want,results
    assert results['dropped_guard']==want[:-1]+[[2**32-1,1,1]],results
    results.update(compiler_pin=os.environ['K_PIN'],command='python3 -B oracle/limit.py')
    Path('oracle/limit.json').write_text(json.dumps(results,indent=2)+'\n')
    return results

if __name__=='__main__':print(check(Path(os.environ['TMPDIR'])))
