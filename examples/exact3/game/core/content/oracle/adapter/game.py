"""Build the same typed game over the stock and adapted release Wasm libraries."""
from pathlib import Path
import os,json,subprocess
here=Path(__file__).resolve().parent
work=Path.cwd()
target="wasm32-unknown-unknown"
abi=(work/'abi/content.rs').read_text()
assert abi.count('unsafe extern "C" {')==1
wasm=work/'abi/game.rs'
wasm.write_text(abi.replace('unsafe extern "C" {','#[link(wasm_import_module="env")]\nunsafe extern "C" {'))
for label,tree in [('stock',Path(os.environ['RUST_TREE'])),('adapted',work/'integrated')]:
    env=dict(os.environ,CONTENT_ABI=str(wasm),CARGO_PKG_NAME='exact-game-core',
             CARGO_TARGET_DIR=str(work/('game-'+label)))
    env.pop('CARGO_ENCODED_RUSTFLAGS',None)
    game=tree/'game'
    log=subprocess.check_output(['cargo','build','--offline','--locked','--release','--target',target,
        '-p','exact-game-core','--lib','--message-format=json'],env=env,cwd=game,text=True)
    items=[json.loads(line) for line in log.splitlines() if line.startswith('{')]
    deps=sorted({str(Path(f).parent) for item in items for f in item.get('filenames',[])})
    libs=['--extern='+item['target']['name']+'='+f for item in items for f in item.get('filenames',[])
          if f.endswith('.rlib') and item['target']['name'] in ('exact_game_core','exact_game_data','exact_game_store')]
    subprocess.run(['rustc','--target',target,'--edition=2021','-O','--crate-type=cdylib','-Cdebug-assertions=off',
        *['-Ldependency='+d for d in deps],*libs, here/'game.rs','-o',work/f'game_{label}.wasm'],
        cwd=game,env=env,check=True)
subprocess.run(['node',here/'game.mjs'],check=True)
