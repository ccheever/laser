"""Build the published K motion dependency and stage its own typed facade."""
import os, sys, shutil, subprocess, json
from pathlib import Path

work=Path(os.environ["TMPDIR"])/"motion"
work.mkdir(exist_ok=True)
rust=Path(os.environ.get("RUST_TREE") or Path(os.environ.get("LANE_ROOT","."))/'rust')
abi=work/"abi"
abi.mkdir(exist_ok=True)
os.chdir("vendor/motion")
sys.path.insert(0,str(Path("oracle").resolve()))
from schemas import separate

def run(*args):
    print(" ".join(map(str,args)),flush=True)
    return subprocess.check_output(args,text=True)

def build():
    src=work/"motion.lsrk"
    code="\n".join(Path(p).read_text() for p in Path('join').read_text().splitlines())+"\n"
    body,_=separate(code,work)
    # Pin 91ed8193 rejects a fresh local remainder at Lean cutpoints.
    # For unsigned a and positive d, (a/d)*d <= a. Neither op wraps.
    # Keep the dependency intact and lower just these five bindings.
    if os.environ['K_PIN'].startswith('91ed8193'):
        for name,x,n,count in [('it','e',3,1),('shift','offset',24,1),
                               ('rem','exponent',9,2),('rest','places',13,1)]:
            old=f'let {name}={x}%{n}'
            assert body.count(old)==count
            body=body.replace(old,f'let {name}={x}-%(({x}/{n})*%{n})')
    src.write_text(body)
    run(os.environ['LASER'],'build',src,'--release','--lean','--symbol-prefix','applemotion',
        '--emit-abi',abi,'--static-lib',abi/'libmotion.a','--json')
    run('rustc','--edition=2021','--crate-name','laser_motion','--crate-type','rlib',abi/'motion.rs',
        '-Lnative='+str(abi),'-lstatic=motion','--out-dir',abi)

if __name__=='__main__': build()

def stage():
    # Reuse only the dependency's facade construction from its check.
    # Its workspace builder, test runner and evidence writer never run here.
    import re
    from groups import inputs
    from fixtures import declarations
    from exports import exports
    from gesture import adapter
    code=Path('oracle/check.py').read_text()
    block=code[code.index('def link_adapter'):code.index('def cross_checks')]
    base=work/'facade'
    if base.exists(): shutil.rmtree(base)
    shutil.copytree(rust/'motion/src',base/'motion/src')
    scope=dict(d=work,abi=abi,call=run,oracle=Path('oracle'),adapt=Path('oracle/adapter'),
               base=base,adapter=adapter,declarations=declarations,inputs=inputs,re=re,
               stage={},Path=Path,source=lambda files:'\n'.join(inputs()[f].read_text() for f in files))
    manifest=code[code.index('entries ='):code.index('libm =')]
    exec(manifest+block,scope)
    prepare=code[code.index('def integrate():'):]
    prepare=prepare[prepare.index('    for entry in entries:'):prepare.index('    from exports import exports')]
    import textwrap
    exec(textwrap.dedent(prepare),scope)
    lib=base/'motion/src/lib.rs'
    public,_=exports(lib.read_text(),scope['module_paths'].values(),
                     re.findall(r'^(?:pub )?(?:fn|sum|record|const) (\w+)',(work/'motion.lsrk').read_text()+'\n'+(work/'schema.lsrk').read_text(),re.M))
    lib.write_text(Path('oracle/adapter/lib.rs').read_text().replace('// EXPORTS',public))
    run('rustc','--edition=2021','--crate-name','exact_motion','--crate-type','rlib',
        '--extern','laser_motion='+str(abi/'liblaser_motion.rlib'),lib,'--out-dir',abi)
    return base

if __name__=='__main__' and sys.argv[1:]!=['build']: stage()
