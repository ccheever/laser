"""Independent scratch overlay. No file in the source game is opened for writing."""
import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
oracle = root/'oracle'
env = os.environ
laser = env['LASER']
tree = Path(env['RUST_TREE']).resolve()
rel = root.relative_to(next(p for p in root.parents if p.name=='game'))
package = 'exact-game-'+str(rel).replace('/','-')
work = Path(env['CARGO_TARGET_DIR']).resolve()/'ports'/package
game = work.parent/'game'
crate = game/rel
bench = 'bench' in sys.argv
work.mkdir(parents=True, exist_ok=True)
env['TMPDIR'] = str(work)
pin = Path(env.get('KPORT',work))/'compiler-pin'
evidence = dict(rust='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
    compiler=pin.read_text().strip() if pin.exists() else env.get('LASER_PIN','dc92ac9bdf9c69cb80b57c2959c232341494323a'),
    host=platform.platform(), commands=[])
def run(*args, cwd=work, reject=False):
    args=list(map(str,args))
    print(' '.join(args),flush=True)
    proc=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    s=proc.stdout
    entry=dict(command=' '.join(args).replace(str(work),'$WORK').replace(str(root),'$ROOT').replace(laser,'$LASER'),exit=proc.returncode)
    evidence['commands'].append(entry)
    if args[0]=='cargo':
        entry['passed']=sum(map(int,re.findall(r'test result: .*? (\d+) passed',s)))
        entry['failed']=sum(map(int,re.findall(r'test result: .*? (\d+) failed',s)))
        print(s[-1200:])
    if reject:
        if not proc.returncode or 'pilot=' not in s:
            raise RuntimeError('mutation did not fail in replay\n'+s[-1500:])
    elif proc.returncode:
        raise RuntimeError(s[-4000:])
    return s

def overlay():
    if game.exists(): shutil.rmtree(game)
    for item in tree.iterdir():
        dest=game.parent/item.name
        if item.name not in ['game','.git','target'] and not dest.exists():
            dest.symlink_to(item)
    shutil.copytree(tree/'game', game,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    env['VECTORS']=str(work/'vectors.lsrk')

def cargo(*args):
    return run('cargo',args[0],'--offline','--locked','-p',package,*args[1:],cwd=game)

def build():
    src='\n'.join((root/f).read_text() for f in Path('join').read_text().split())
    names=re.findall(r'^(?:pub )?(?:fn|record|sum|const|owner) (\w+)',src,re.M)
    assert len(names)==len(set(names))
    (work/'port.lsrk').write_text(src)
    report=json.loads(run(laser,'verify','port.lsrk','--lean','--json'))
    assert report['lean_certify_ok'] and report['ok']
    evidence['lean']=dict(approved=report['lean_approved_sites'],residual=report['lean_total_sites']-report['lean_approved_sites'])
    run(laser,'build','port.lsrk','--release','--lean','--emit-abi','native')
    run(laser,'build','port.lsrk','--release','--lean','--target=wasm32','-o','port.wasm')
    run('clang','-O3','-std=c11','-ffp-contract=off','-c','native/port.c','-o','port.o')
    run('llvm-ar','rcs','libport.a','port.o')
    return src

def replay(src):
    overlay()
    with (crate/'src/lib.rs').open('a') as f:
        f.write(f'\n#[cfg(test)] #[path="{oracle}/harvest.rs"] mod port_oracle;\n')
    cargo('test','--lib','port_oracle::harvest')
    vectors=Path(env['VECTORS']).read_text()
    assert vectors.count('pub fn test_')
    (work/'suite.lsrk').write_text(src+'\n'+vectors)
    print(run(laser,'test','suite.lsrk')[-300:])
    evidence['three_arm_tests']=vectors.count('pub fn test_')
    (oracle/'vectors.lsrk').write_text(vectors)
    mutations=json.loads((oracle/'mutations.json').read_text())
    for i,(a,b) in enumerate(mutations):
        assert a in src,a
        path=f'mutant{i}.lsrk'
        (work/path).write_text(src.replace(a,b,1)+'\n'+vectors)
        run(laser,'test',path,reject=True)
    evidence['refused_mutations']=len(mutations)

src=build()
replay(src)
(root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
