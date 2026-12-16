"""Exercise the release-only branches of the assigned Rust tests."""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess

from cases import FILES


def check(here,rust,work):
    build=work/'store-joined-check'
    result={}
    cmd=['cargo','test','--release','--offline','--locked','--tests']
    for mode in ['stock','adapted']:
        folder=work/('release-'+mode)
        tests=folder/'tests'
        tests.mkdir(exist_ok=True,parents=True)
        for file in FILES:
            source=rust/'game/store/tests'/(file+'.rs')
            shutil.copyfile(source,tests/source.name)
        src=rust/'game/store' if mode=='stock' else work/'answers/store'
        manifest=(here.parent/'oracle/Cargo.toml').read_text().split('[[bin]]')[0]
        manifest=manifest.replace('../../../../../../rust/game/store',str(src)).replace('../../../../../../rust/game/data',str(rust/'game/data'))
        profile=(rust/'game/Cargo.toml').read_text().split('[profile.release]')[1].split('[')[0]
        assert 'overflow-checks = true' in profile
        (folder/'Cargo.toml').write_text(manifest+'\n[profile.release]\n'+profile)
        shutil.copyfile(here.parent/'oracle/Cargo.lock',folder/'Cargo.lock')
        env=dict(os.environ, CARGO_TARGET_DIR=str(folder/'target'), STORE_BUILD=str(build),
                 STORE_BINDINGS=str(build/'abi/store.rs'), CARGO_BUILD_JOBS='1')
        for key,name in [('SLAB','slab'),('SLOT','directory'),('HOLD','holds'),('TIE','ties')]:
            env[key+'_BINDINGS']=str(build/'probes'/(name+'.rs'))
        log=folder/'result.log'
        with log.open('w') as f:
            subprocess.run(cmd,cwd=folder,env=env,stdout=f,stderr=subprocess.STDOUT,check=True)
        counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',log.read_text())
        assert len(counts)==len(FILES)
        result[mode]=dict(passed=sum(int(x) for x,_ in counts),ignored=sum(int(y) for _,y in counts))
        print('Release',mode,result[mode],flush=True)
    assert result['stock']==result['adapted'] and result['stock']['passed']
    result.update(command=' '.join(cmd),files=FILES)
    (here/'release.json').write_text(json.dumps(result,indent=2)+'\n')
    return result


if __name__=='__main__':
    check(Path.cwd(),Path(os.environ['RUST_TREE']),Path(os.environ['CARGO_TARGET_DIR']).parent/'store_group/scratch')
