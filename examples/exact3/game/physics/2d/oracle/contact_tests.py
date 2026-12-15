"""Additional tests with K support, contact and terrain witness construction."""
import os
from pathlib import Path
from adapter import adapt
from adapter.geometry import contacts
from overlay import copy_source,s,game
from results import counts

def exercise(run):
    # Cargo's original test build has compiled the crate's dev dependencies.
    root=Path(os.environ['CARGO_TARGET_DIR'])/'debug'
    src=copy_source('contacts')
    adapt(src)
    contacts(src)
    flags=['rustc','--edition=2021','--crate-name=exact_game_physics_2d','--test',
           '-Copt-level=1','-Cdebug-assertions=yes','-Coverflow-checks=yes']
    for path in sorted({p.parent for pattern in ['*.rlib','*.so','*.rmeta'] for p in root.rglob(pattern)}):
        flags+=['-L','dependency='+str(path)]
    for name in ['collide','core','math','spatial','data','replay','physics_core','physics_sources']:
        key='exact_game_'+name
        lib,=root.rglob('lib'+key+'-*.rlib')
        flags+=['--extern',key+'='+str(lib)]
    flags+=['--extern','p2_bridge=libp2_bridge.rlib']
    run(*flags,src/'lib.rs','-o','contact_tests',env=dict(os.environ,CARGO_PKG_NAME='exact-game-physics-2d',CARGO_MANIFEST_DIR=str(src.parent)))
    filters=['--include-ignored','--test-threads=2','geometry_corpus::','relaxation_tests::','closed_form::','solver::lanes::tests::']
    stock,=[p for p in root.rglob('exact_game_physics_2d-*') if p.is_file() and os.access(p,os.X_OK)]
    reference=run(stock,*filters,negative=True)
    (s/'contact_reference.log').write_text(reference)
    out=run(s/'contact_tests',*filters,negative=True)
    (s/'contact_expanded.log').write_text(out)
    print(out[-750:])
    return counts(out)
