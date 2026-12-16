"""Exercise the capability boundary in a scratch tree, outside the positive gate."""
from pathlib import Path
import json,os,shutil,subprocess,tempfile
here=Path(__file__).resolve().parent
work=Path(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR']))
print(work,flush=True)
rust=Path(os.environ['RUST_TREE'])
laser=os.environ['LASER']
os.chdir(work)
for file in here.glob('*.lsrk'): shutil.copy(file,work)
shutil.copy(here.parent/'vendor/game/render-core/types.lsrk',work)
files=['identity.lsrk','loans.lsrk']
report=json.loads(subprocess.check_output([laser,'test',*files,'--json'],text=True))
assert report['test_report_version']==2 and report['ok'] and not report['entry_errors']
assert [e['path'] for e in report['entries']]==files
assert all(e['status']=='complete' for e in report['entries']) and report['passed']==3
print('Identity and loan probes',report['passed'])
for probe,reason in [('pass.lsrk','function parameters require a private function'),
                     ('subscription.lsrk','expected one typed field per line')]:
    p=subprocess.run([laser,'check',probe],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    print(p.stdout)
    assert p.returncode and reason in p.stdout
subprocess.run([laser,'build','glyph.lsrk','--lean','--release','--emit-abi','abi','--static-lib','glyph.a'],check=True)
cargo=subprocess.check_output(['cargo','build','-p','exact-game-2d','--offline','--locked','--release','--message-format=json'],cwd=rust/'game',text=True)
libs={m['target']['name']:f for m in map(json.loads,cargo.splitlines()) if m['reason']=='compiler-artifact'
      for f in m['filenames'] if f.endswith(('.rlib','.dylib','.so'))}
flags=['-Ldependency='+d for d in sorted({str(Path(f).parent) for f in libs.values()})]
for dep in ['exact_game_render_core','exact_game_asset']: flags+=['--extern',dep+'='+libs[dep]]
for name,expected,n in [('private','E0616',8),('constant','E0015',1)]:
    shutil.copy(here/(name+'.rs'),work)
    p=subprocess.run(['rustc','--edition=2021','--crate-type=lib',name+'.rs',*flags],stderr=subprocess.PIPE,text=True)
    print(p.stderr)
    assert p.returncode and p.stderr.count('error['+expected+']')==n and p.stderr.count('error[')==n
