from pathlib import Path
import os,shutil
from check import run,rust,root,work,harness
from bench import measure

def benchmark(abi):
    flags=harness(True)
    src=work/'src'
    shutil.copytree(rust/'layout/grid/src',src)
    from install import install
    install(work)
    native=work/'libgd_native.rlib'
    (abi/'lib.rs').write_text('pub mod simple;\n')
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-type=rlib','--crate-name=gd_native',
        abi/'lib.rs','-Lnative='+str(abi),'-lstatic=simple','-o',native,cwd=rust)
    common=[f for f in flags if not f.startswith('--extern=exact_layout_grid=')]
    common+=['-Ldependency='+str(work),'--extern=gd_native='+str(native)]
    for name,path in [('exact_layout_grid',rust/'layout/grid/src'),('grid_with_geometry',src)]:
        dst=work/('lib'+name+'.rlib')
        run('rustc',path/'lib.rs',*common,'--crate-type=rlib','--crate-name='+name,'-o',dst,cwd=rust)
    flags=common+['--extern='+n+'='+str(work/('lib'+n+'.rlib')) for n in ('exact_layout_grid','grid_with_geometry')]
    fixture=(rust/'layout/grid/tests/grid_lanes.rs').read_text().split('#[test]')[0]
    (work/'lane_fixture.rs').write_text(fixture[fixture.index('use core::pin'):])
    os.environ['GEOMETRY_WORK']=str(work)
    exe=work/'tx_timing'
    run('rustc',root/'simple/oracle/bench.rs',*flags,'-o',exe,cwd=rust)
    os.chdir(root/'simple')
    for mode in ('section-fixed','section-flex'):
        measure(run,exe,mode)
