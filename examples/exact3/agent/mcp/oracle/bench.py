from pathlib import Path
import os,json,subprocess
w=Path(os.environ['S'])
r=Path(os.environ['RUST_TREE'])
def run(*args):
    return subprocess.check_output(args,cwd=r,text=True)
data=run('cargo','build','--release','--offline','--locked','-p','exact-agent-mcp','--lib','--message-format=json')
d=w/'optdeps'
d.mkdir(exist_ok=True)
for link in d.iterdir():
    if link.is_symlink(): link.unlink()
for row in map(json.loads,data.splitlines()):
    for f in row.get('filenames',[]):
        if f.endswith(('.rlib','.so','.dylib')):
            link=d/Path(f).name
            if not link.is_symlink():link.symlink_to(f)
            if row['target']['name']=='exact_agent_mcp':lib=f
run('rustc','--edition=2021','-O','-C','panic=abort','-C','lto=thin',Path(__file__).with_suffix('.rs').resolve(),
    '--extern','exact_agent_mcp='+lib,'-L','dependency='+str(d),'-L',w,'-lstatic=mcp','-o',w/'bench')
subprocess.run([w/'bench'],cwd=w,check=True)
