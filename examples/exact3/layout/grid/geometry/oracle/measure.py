"""Compare only geometry substitutions in the same optimized solver."""
import os
import shutil
from pathlib import Path
from check import run,work,rust,root,harness
from bench import measure
from install import install

def native_flags():
    abi=work/'abi'
    native=work/'libgd_native.rlib'
    (abi/'entry.rs').write_text('pub mod geo;\n')
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-type=rlib','--crate-name=gd_native',
        abi/'entry.rs','-Lnative='+str(abi),'-lstatic=geo','-o',native,cwd=rust)
    return ['--extern=gd_native='+str(native),'-Ldependency='+str(work)]

def walks(grid,flags):
    # The same private-method shim on both solver sources. Only the
    # candidate uses the native K binding. Inputs and hints are identical.
    stock=work/'stock'
    shutil.copytree(rust/'layout/grid/src',stock)
    libs=[]
    for name,src in [('gd_stock',stock),('gd_k',grid/'src')]:
        lib=work/('lib'+name+'.rlib')
        with (src/'lib.rs').open('a') as out:
            print("""
pub fn gd_walk(tree: &dyn LayoutTree, node: NodeKey) -> bool {
    geometry::natural_grid_item(tree, node, tree.style(node))
}""",file=out)
        run('rustc',src/'lib.rs',*flags,'--crate-name='+name,'--crate-type=rlib','-o',lib,cwd=rust)
        libs.append('--extern='+name+'='+str(lib))
    # Use the capture proxy's unproven hints without timing its event log.
    proxy=Path('geometry/oracle/full/capture.rs').read_text()
    proxy=proxy[proxy.index('use exact_layout::*;'):]
    record='self.keys.borrow_mut().push(k);'
    assert proxy.count(record)==1
    src=work/'walk.rs'
    src.write_text(proxy.replace(record,'')+'\n'+Path('geometry/oracle/walk_bench.rs').read_text())
    exe=work/'walk'
    run('rustc',src,*flags,*libs,'-o',exe,cwd=rust)
    os.chdir(os.environ['GD_RESULTS'])
    for mode in ['natural-item','natural-walk']:
        measure(run,exe,mode)

def benchmark(walk=False):
    # Build the pinned Rust solver against the same API field readers as K.
    # Both archives use the same release profile and layout dependency.
    import check
    from runpy import run_path
    dst=work/'bench'
    shutil.copytree(rust,dst,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    run_path('geometry/oracle/full/api.py')['access'](dst)
    check.rust=dst
    os.environ['CARGO_TARGET_DIR']=str(work/'bench-target')
    # The parent enables ThinLTO. Our portable Cargo profile emits native objects.
    flags=[flag for flag in harness() if not flag.startswith('-Clto=')]
    grid=dst/'layout/grid'
    install(grid,readers=True)
    shutil.copyfile('geometry/oracle/adapter/style.rs',grid/'src/style.rs')
    flags+=native_flags()
    if walk:
        return walks(grid,flags)
    lib=work/'libgrid_with_geometry.rlib'
    run('rustc',grid/'src/lib.rs',*flags,'--crate-name=grid_with_geometry','--crate-type=rlib','-o',lib,cwd=rust)
    fixture=(rust/'layout/grid/tests/grid_solver.rs').read_text().split('fn run_frame(')[0]
    (work/'fixture.rs').write_text(fixture)
    os.environ['GEOMETRY_WORK']=str(work)
    exe=work/'timing'
    run('rustc',root/'geometry/oracle/bench.rs',*flags,'--extern=grid_with_geometry='+str(lib),'-o',exe,cwd=rust)
    os.chdir(os.environ['GD_RESULTS'])
    for mode in ['alignment','solve']:
        measure(run,exe,mode)
