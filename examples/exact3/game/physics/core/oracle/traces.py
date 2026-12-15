"""Take a hash immediately after every step of both architecture fixtures."""
from pathlib import Path
import json,os,re,shutil,subprocess,sys
def workspace(root,original):
    if root.exists():shutil.rmtree(root)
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
        end=int(re.search(r'for tick in 1\.\.=(\d+)',code)[1])
        runs=len(re.findall(r'\btrace\(',code.split('pub fn digest()',1)[1].split('\n}',1)[0]))
        assert runs and end and [int(row.split()[1]) for row in rows]==list(range(1,end+1))*runs
        results[tier]=dict(command=cmd,hashes=rows)
    return results
if __name__=='__main__':
    s=Path(os.environ["S"])
    root=s/"stock"
    workspace(root,Path(os.environ["RUST_TREE"]))
    (s/'stock.json').write_text(json.dumps(traces(root)))
