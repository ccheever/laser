from pathlib import Path
import hashlib, json, os, platform, shutil, subprocess, sys
here = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
ref = Path(os.environ["RUST_TREE"]).resolve()
laser = os.environ["LASER"]
evidence = dict(exact3="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
                compiler="dc92ac9bdf9c69cb80b57c2959c232341494323a",
                binary=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
                host=platform.platform(), commands=[])
def run(*args, cwd=work, fail=False):
    cmd = " ".join(map(str,args)).replace(laser,'laser').replace(str(here)+"/","")
    print(cmd)
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    evidence['commands'].append(dict(cmd=cmd,status=p.returncode))
    if bool(p.returncode) != fail:
        print(p.stdout[-5000:])
        raise SystemExit(1)
    return p.stdout

def workspace(folder):
    root = work/folder
    root.mkdir(exist_ok=True)
    for name in ['gpu','android','apple']:
        if not (root/name).is_symlink():
            (root/name).symlink_to(ref/name)
    game = root/'game'
    game.mkdir(exist_ok=True)
    for f in (ref/'game').iterdir():
        if f.name=='web':
            shutil.copytree(f,game/'web',dirs_exist_ok=True)
        elif not (game/f.name).is_symlink():
            (game/f.name).symlink_to(f)
    return game

def verify(src):
    v=json.loads(run(laser,'verify',src,'--lean','--json'))
    assert v['ok'] and v['lean_certify_ok']
    evidence['lean']=dict(approved=v['lean_approved_sites'],residual=v['lean_total_sites']-v['lean_approved_sites'],functions=v['verified_fns'])

if sys.argv[1:]==["bench"]:
    game=workspace("bench")
    (work/"web.lsrk").write_text(Path("stamp.lsrk").read_text())
    run(laser,'build','web.lsrk','--release','--lean','--emit-abi','benchabi','--static-lib','libweb.a')
    os.environ["WEB_ABI"]=str(work/"benchabi/web.rs")
    shutil.copyfile('oracle/bench.rs',game/'web/examples/bench.rs')
    (game/'web/build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",std::env::var("TMPDIR").unwrap());println!("cargo:rustc-link-lib=static=web");}')
    print(run('cargo','run','--quiet','--offline','--locked','--release','-p','exact-game-web','--example','bench',cwd=game))
    sys.exit()
game=workspace("stock")
shutil.copyfile('oracle/stamp.rs',game/'web/examples/stamp.rs')
vectors=run('cargo','run','--quiet','--offline','--locked','-p','exact-game-web','--example','stamp',cwd=game)
(work/'stamp.lsrk').write_text(vectors)
assert vectors==Path('oracle/stamp.lsrk').read_text()
src=Path('stamp.lsrk').read_text()
(work/'web.lsrk').write_text(src)
verify('web.lsrk')
(work/'suite.lsrk').write_text(src+vectors)
print(run(laser,'test','suite.lsrk')[-300:])
bad=src.replace('==0x7ff0000000000000','!=0x7ff0000000000000')
(work/'bad.lsrk').write_text(bad+vectors)
msg=run(laser,'test','bad.lsrk',fail=True)
print(msg[-300:])
assert 'test_stamp_' in msg
evidence['replayed']=vectors.count('pub fn test_')
evidence['mutations']=1
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
