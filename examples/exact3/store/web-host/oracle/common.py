from pathlib import Path
import json, os, subprocess

env = os.environ
root = Path.cwd()
rust = Path(env['RUST_TREE']).resolve()
work = Path(env['CARGO_TARGET_DIR']).resolve() / ('web_host_bench' if os.environ.get('WH_BENCH') else 'web_host_check')
work.mkdir(exist_ok=True, parents=True)
laser = env['LASER']
commands = []
def run(*args, cwd=None, refuse=False):
    args = list(map(str,args))
    print(Path(args[0]).name, args[1:3],flush=True)
    p = subprocess.run(args,cwd=cwd or work,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    commands.append({'cmd':' '.join(args).replace(str(work),'$WORK').replace(str(root),'$ROOT').replace(str(rust),'$RUST_TREE').replace(laser,'$LASER').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR'),'exit':p.returncode})
    if bool(p.returncode) != refuse:
        print(p.stdout[-5000:])
        raise SystemExit(f"unexpected exit {p.returncode} from {args}")
    return p.stdout

def libraries(target=None):
    cmd=['cargo','build','--offline','--locked','--release','--message-format=json']
    for name in ('api','web','files','faults','memory'):cmd+=['-p','exact-store-'+name]
    if target:cmd+=['--target',target]
    args=['--edition=2021','-O','-Awarnings']
    if target:args+=['--target',target]
    for line in run(*cmd,cwd=rust).splitlines():
        if not line.startswith('{'):continue
        obj=json.loads(line)
        for lib in obj.get('filenames',[]):
            if lib.endswith('.rlib'):
                args+=['--extern',obj['target']['name']+'='+lib,'-L','dependency='+str(Path(lib).parent)]
    return args
