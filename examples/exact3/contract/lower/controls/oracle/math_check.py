"""Test the six motion entry points against pinned libm and measure host drift."""
from check import *

def math_check():
    path=work/'math'
    shutil.copytree(here/'math',path,dirs_exist_ok=True)
    shutil.copy(work/'abi/controls.rs',path/'src')
    run('math_build','cargo','rustc','--offline','--locked','--release','--','-L',work,'-l','static=controls',cwd=path)
    output=run('math',work.parent/'release/controls-math')
    print(output,flush=True)
    result={}
    for line in output.splitlines():
        name,n,diff,ulp=line.split()
        result[name]=dict(matched_libm=int(n),platform_differences=int(diff),max_ulp=int(ulp))
    assert set(result)=={'motion_math_'+k for k in ('exp','expm1','ln','sin','cos','sqrt')}
    return result

if __name__=='__main__': math_check()
