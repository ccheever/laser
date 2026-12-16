"""Compare the unmodified store and rollback entries on real Web sessions."""
import os,sys,json,subprocess,shutil
from pathlib import Path as P
out=P(os.environ['CARGO_TARGET_DIR'])/'port-sounding'
root=P(os.environ['RUST_TREE'])/'game/web/sounding/examples'
probe=out/'exports.rs'
probe.write_text(''.join(f'#[path="{root/name}.rs"] mod {name};\n' for name in ('kept','rollback'))+P('oracle/exports.rs').read_text())
dirs=set()
libs={}
for line in P(sys.argv[1]).read_text().splitlines():
    if not line.startswith('{'):continue
    row=json.loads(line)
    for f in row.get('filenames',[]):
        if f.endswith(('.rlib','.so','.dylib')):dirs.add(P(f).parent)
        if f.endswith('.rlib'):libs[row['target']['name']]=f
shutil.copyfile('vendor/web/sound/sound.lsrk',out/'sound.lsrk')
subprocess.run([os.environ['LASER'],'build',out/'sound.lsrk','--lean','--release','--emit-abi',out/'sound-abi','--static-lib',out/'libsound.a'],check=True,stdout=subprocess.DEVNULL)
args=['rustc','--edition=2021',probe,'-o',out/'exports','-Awarnings']
for d in sorted(dirs):args+=['-L','dependency='+str(d)]
for dep in ['web','web_store','web_sound','web_sounding','core','drift']:
    name='exact_game_'+dep
    args+=['--extern',name+'='+libs[name]]
for unit in ('page','sound','sounding'):
    dest=out/('libadapter_'+unit+'.rlib')
    src=out/('abi' if unit=='sounding' else unit+'-abi')/(unit+'.rs')
    subprocess.run(['rustc','--edition=2021','--crate-name','adapter_'+unit,'--crate-type=rlib',src,'-L','native='+str(out),'-l','static='+unit,'-o',dest],check=True)
    args+=['--extern',('k' if unit=='sounding' else unit)+'='+str(dest)]
subprocess.run(args,check=True)
subprocess.run([out/'exports'],check=True)
