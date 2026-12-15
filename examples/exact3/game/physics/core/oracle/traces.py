"""Take a hash immediately after every step of both architecture fixtures."""
from pathlib import Path
import json,os,re,shutil,subprocess,sys
def workspace(root,original):
    if not root.exists():
        shutil.copytree(original/"game",root/"game",symlinks=True)
        for part in ["apple","android","gpu"]:(root/part).symlink_to(original/part,target_is_directory=True)
        shutil.copy(original/"rust-toolchain.toml",root)
def traces(root):
    results={}
    for tier in ['2d','3d']:
        crate=root/'game/physics'/tier
        path=crate/'tests/architecture/scene.rs'
        code=re.sub(r'#\[path = "([^"]+)"\]',lambda m:f'#[path = "{path.parent/m[1]}"]',path.read_text())
        code=code.replace('sim.step(1);','sim.step(1); println!("step {} {:016x}",tick,sim.hash());')
        (crate/'examples/pc_trace.rs').write_text(code+'\nfn main(){digest();}\n')
        cmd=['cargo','run','--offline','--locked','-p','exact-game-physics-'+tier,'--example','pc_trace']
        r=subprocess.run(cmd,cwd=crate,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
        if r.returncode:print(r.stderr[-2400:]);r.check_returncode()
        rows=r.stdout.splitlines()
        assert len(rows)==600 and all(int(row.split()[1])==1+i%300 for i,row in enumerate(rows))
        results[tier]=dict(command=cmd,hashes=rows)
    return results
if __name__=='__main__':
    s=Path(os.environ["S"])
    root=s/"stock"
    workspace(root,Path(os.environ["LANE_ROOT"])/"rust")
    (s/'stock.json').write_text(json.dumps(traces(root)))
