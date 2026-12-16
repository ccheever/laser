import json, os, re, subprocess, sys
from pathlib import Path
w=Path(sys.argv[1])
root=Path(os.environ['RUST_TREE'])/'game'
cases=(root/'camera/tests/camera.rs').read_text()
views=re.search(r'fn check_frame\(.*?let views = (\[.*?\]);', cases,re.S)[1]
(w/'views.rs').write_text(views)
libs=[f for line in (w/'cargo.jsonl').read_text().splitlines() for f in json.loads(line).get('filenames',[])]
def lib(name):
    return next(f for f in libs if Path(f).name.startswith('lib'+name) and f.endswith('.rlib'))
deps=['-Ldependency='+p for p in sorted({str(Path(f).parent) for f in libs})]
base=deps+['--extern','exact_game_core='+lib('exact_game_core')]
args=base+['--extern','exact_game_camera='+lib('exact_game_camera')]
os.environ['VIEWS']=str(w/'views.rs')
import shutil
os.environ['CARGO_PKG_NAME']='exact-game-camera'
for src in ['pack.rs','rigs.rs','rect.rs','edges.rs','fixtures.rs','audit.rs','boundaries.rs','continuations.rs']:
    shutil.copy('oracle/'+src,w)
shutil.copy(root/'camera/tests/common/script.rs',w)
for name in ['rect','rigs']:
    subprocess.run(['rustc','--edition=2021',w/(name+'.rs'),*args,'-o',w/name],check=True)
    with (w/(name+'.tsv')).open('w') as f, (w/(name+'.errors')).open('wb') as errors:
        subprocess.run([w/name],check=True,stdout=f,stderr=errors)
# Built for typed delivery, the same programs record each Refusal value.
typed=w/'libstock_typed.rlib'
subprocess.run(['rustc','--edition=2021',root/'camera/src/lib.rs','--crate-type=rlib','--crate-name=exact_game_camera',
    '--cfg','exact_camera_delivery_refusals',*base,'--extern','exact_game_math='+lib('exact_game_math'),'-o',typed],check=True)
for name in ['rect','rigs']:
    subprocess.run(['rustc','--edition=2021',w/(name+'.rs'),*base,'--extern','exact_game_camera='+str(typed),'-o',w/(name+'-typed')],check=True)
    with (w/(name+'.typed-rows')).open('w') as f, (w/(name+'.typed')).open('wb') as errors:
        subprocess.run([w/(name+'-typed')],check=True,stdout=f,stderr=errors)
    assert (w/(name+'.typed-rows')).read_text()==(w/(name+'.tsv')).read_text(),name
script=(w/'script.rs').read_text()
assert script.count('0..600u64')==1
(w/'prefix.rs').write_text(script.replace('0..600u64','0..std::env::var("CAMERA_TICKS").unwrap().parse::<u64>().unwrap()'))
shutil.copy('oracle/digest.rs',w)
subprocess.run(['rustc','--edition=2021',w/'digest.rs',*args,'-o',w/'prefix'],check=True)
with (w/'digest.tsv').open('w') as f:
    subprocess.run([w/'prefix'],stdout=f,check=True)
subprocess.run(['rustc','--edition=2021',Path('oracle/textvec.rs').resolve(),'-o',w/'textvec'],check=True)
with (w/'text.tsv').open('w') as f:
    subprocess.run([w/'textvec'],stdout=f,check=True)
