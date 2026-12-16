"""The audit's lanes::low substitution must escape skip alone and fail the flip gate."""
from pathlib import Path
import subprocess
from controls import probe

def substitution(lib,out,env):
    test=Path('oracle/entries.rs').read_text().split('fn lane_operations()')[1].split('#[test]')[0]
    test=test.replace('use exact_game_physics_core::lanes::*','use crate::lanes::*')
    code=Path('oracle/adapter/lanes.rs').read_text().split('#[cfg(test)]')[0]
    original='apply(45,a,b,[0;4])'
    assert code.count(original)==1
    altered=code.replace(original,'let _ignored='+original+'; F(std::array::from_fn(|i|if a.0[i]<=b.0[i]{a.0[i]}else{b.0[i]}))')
    api='pc_lanes.45'
    report={}
    for name,src in [('forward',code),('discard',altered)]:
        file=out/(name+'.rs')
        file.write_text('#![allow(dead_code)]\nuse pc_bridge::ffi; mod lanes{'+src+'}\n#[test] fn lane_operations()'+test)
        binary=file.with_suffix('')
        args=['rustc','--edition=2021','--test',str(file),'-Ldependency='+str(out),
              '--extern','pc_bridge='+str(lib),'-o',str(binary)]
        subprocess.run(args,check=True)
        path=out/'low.calls'
        def check(**extra):
            path.write_text('')
            r=subprocess.run([binary],env=dict(env,PC_CALLS=str(path),**extra),text=True,stdout=subprocess.PIPE)
            return r.returncode,path.read_text().splitlines()
        ok,calls=check()
        assert not ok and 'lane_operations\t'+api in calls
        skip,calls=check(PC_SKIP_K=api)
        assert skip and '!'+api in calls
        flip,calls=check(PC_FLIP_K=api)
        assert '~'+api in calls and bool(flip)==(name=='forward')
        result=probe(api,[(1,'entries','lane_operations',binary,out)],env,path)
        assert bool(result)==(name=='forward')
        report[name]=dict(compile=args,normal=ok,skip=skip,flip=flip,accepted=bool(result))
    return report
