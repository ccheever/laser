"""Compare only geometry substitutions in the same optimized solver."""
import os
import shutil
from pathlib import Path
from check import run,work,rust,root,harness
from bench import measure
from install import install, projected_flags

def native_flags():
    abi=work/'abi'
    native=work/'libgd_native.rlib'
    (abi/'entry.rs').write_text('pub mod geo;\n')
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-type=rlib','--crate-name=gd_native',
        abi/'entry.rs','-Lnative='+str(abi),'-lstatic=geo','-o',native,cwd=rust)
    return ['--extern=gd_native='+str(native),'-Ldependency='+str(work)]

def benchmark():
    flags=projected_flags()
    grid=work/'grid'
    shutil.copytree(rust/'layout/grid/src',grid/'src')
    install(grid)
    shutil.copyfile('geometry/oracle/adapter/style.rs',grid/'src/style.rs')
    flags+=native_flags()
    lib=work/'libgrid_with_geometry.rlib'
    run('rustc',grid/'src/lib.rs',*flags,'--crate-name=grid_with_geometry','--crate-type=rlib','-o',lib,cwd=rust)
    fixture=(rust/'layout/grid/tests/grid_solver.rs').read_text().split('fn run_frame(')[0]
    (work/'fixture.rs').write_text(fixture)
    os.environ['GEOMETRY_WORK']=str(work)
    exe=work/'timing'
    run('rustc',root/'geometry/oracle/bench.rs',*flags,'--extern=grid_with_geometry='+str(lib),'-o',exe,cwd=rust)
    os.chdir(root/'geometry')
    for mode in ['alignment','solve']:
        measure(run,exe,mode)

def walk_benchmark():
    flags=harness()+native_flags()
    src=work/'src'
    shutil.copytree(rust/'layout/grid/src',src)
    oracle=Path('geometry/oracle')
    hook="""
pub(crate) fn walk(t:&dyn LayoutTree,n:NodeKey,left:&mut u16,hint:bool)->bool{
    if hint { natural_grid_item(t,n,t.style(n)) }
    else { natural_box(t,n,t.style(n),12,left) }
}
"""
    with (src/'geometry.rs').open('a') as f:
        f.write(hook)
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod projected {use exact_layout::*; use gd_native::geo::ffi;\n')
        f.write((oracle/'adapter/natural.rs').read_text()+hook+'\n}\n')
        f.write((oracle/'walk_bench.rs').read_text())
    exe=work/'walk'
    run('rustc',src/'lib.rs',*flags,'-o',exe,cwd=rust)
    os.chdir(root/'geometry')
    for mode in ['natural-item','natural-walk']:
        measure(run,exe,mode)
