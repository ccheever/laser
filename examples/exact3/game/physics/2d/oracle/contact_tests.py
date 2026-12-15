"""Additional tests with K support, contact and terrain witness construction."""
import os
from pathlib import Path
from adapter import adapt
from adapter.geometry import contacts
from overlay import copy_source,s,game
from results import counts

def install(src,scheduled,admit):
    adapt(src)
    contacts(src)
    if scheduled:
        from adapter.phase import span
        from adapter import patch
        span(src,'solver','        let b = &mut self.bodies;\n        let roots = &mut self.roots;', '        #[cfg(test)]\n        if self.order_seed',Path('oracle/adapter/schedule.rs').read_text())
        patch(src,'solver','let wide = LANES && self.arrange(room - counted);','let wide = self.wide;')
    if admit:
        span(src,'body','        let (rigid, mass, force, saved)', '        Ok(b)',Path('oracle/adapter/read.rs').read_text())

def test_flags():
    # Cargo's original test build has compiled the crate's dev dependencies.
    root=Path(os.environ.get('P2_STOCK_TARGET',os.environ['CARGO_TARGET_DIR']))/'debug'
    flags=['rustc','--edition=2021','--crate-name=exact_game_physics_2d','--test',
           '-Copt-level=1','-Cdebug-assertions=yes','-Coverflow-checks=yes']
    for path in sorted({p.parent for pattern in ['*.rlib','*.so','*.rmeta'] for p in root.rglob(pattern)}):
        flags+=['-L','dependency='+str(path)]
    for name in ['collide','core','math','spatial','data','replay','physics_core','physics_sources']:
        key='exact_game_'+name
        lib,=root.rglob('lib'+key+'-*.rlib')
        flags+=['--extern',key+'='+str(lib)]
    flags+=['--extern','p2_bridge=libp2_bridge.rlib']
    return root,flags

def exercise(run,scheduled=False,admit=False):
    src=copy_source('contacts')
    install(src,scheduled,admit)
    root,flags=test_flags()
    if admit:
        flags[3]='--crate-type=rlib'
        env=dict(os.environ,CARGO_PKG_NAME='exact-game-physics-2d',CARGO_MANIFEST_DIR=str(src.parent))
        library=s/'libexact_game_physics_2d.rlib'
        run(*flags,src/'lib.rs','-o',library,env=env)
        flags=flags[:2]+['--test']+flags[4:]+['-L','dependency=.','--extern','exact_game_physics_2d='+str(library)]
        results={}
        for name in ['earlier_rows','authoring','compounds','durable_save','kinematic','queries','topology']:
            file=src.parent/'tests'/(name+'.rs')
            assert file.read_bytes()==(game/'physics/2d/tests'/file.name).read_bytes()
            run(*flags,file,'-o',name,env=env)
            out=run(s/name,'--test-threads=2',negative=True)
            (s/(name+'.log')).write_text(out)
            results[name]=counts(out)
            print(name,results[name],flush=True)
        return results
    run(*flags,src/'lib.rs' ,'-o','contact_tests',env=dict(os.environ,CARGO_PKG_NAME='exact-game-physics-2d',CARGO_MANIFEST_DIR=str(src.parent)))
    filters=['--include-ignored','--test-threads=2','geometry_corpus::','relaxation_tests::','closed_form::','solver::lanes::tests::']
    stock,=[p for p in root.rglob('exact_game_physics_2d-*') if p.is_file() and os.access(p,os.X_OK)]
    if not scheduled:
        reference=run(stock,*filters,negative=True)
        (s/'contact_reference.log').write_text(reference)
    out=run(s/'contact_tests',*filters,negative=True)
    (s/'contact_expanded.log').write_text(out)
    print(out[-750:])
    return counts(out)
