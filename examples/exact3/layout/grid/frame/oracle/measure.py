from pathlib import Path
import os,shutil
from check import run,rust,root,work,harness
from bench import measure

def benchmark(abi):
    flags=harness()
    src=work/'src'
    shutil.copytree(rust/'layout/grid/src',src)
    from install import install
    install(work,joined=False)
    native=work/'libgd_native.rlib'
    (abi/'lib.rs').write_text('pub mod frame;\n')
    run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-type=rlib','--crate-name=gd_native',
        abi/'lib.rs','-Lnative='+str(abi),'-lstatic=frame','-o',native,cwd=rust)
    common=[f for f in flags if not f.startswith('--extern=exact_layout_grid=')]
    common+=['-Ldependency='+str(work),'--extern=gd_native='+str(native)]
    for name,path in [('exact_layout_grid',rust/'layout/grid/src'),('grid_with_geometry',src)]:
        dst=work/('lib'+name+'.rlib')
        run('rustc',path/'lib.rs',*common,'--crate-type=rlib','--crate-name='+name,'-o',dst,cwd=rust)
    flags=common+['--extern='+n+'='+str(work/('lib'+n+'.rlib')) for n in ('exact_layout_grid','grid_with_geometry')]
    fixture=(rust/'layout/grid/tests/grid_solver.rs').read_text().split('fn run_frame(')[0]
    (work/'fixture.rs').write_text(fixture)
    os.environ['GEOMETRY_WORK']=str(work)
    exe=work/'frame_timing'
    run('rustc',root/'position/oracle/bench.rs',*flags,'-o',exe,cwd=rust)
    solve=work/'solve.rs'
    fixture=(root/'geometry/oracle/bench.rs').read_text()
    fixture=fixture[:fixture.index("mod reference")]+fixture[fixture.index("include!(concat!(env!(\"GEOMETRY_WORK"):]
    fixture=fixture.replace('let integrated=matches!(std::env::args().nth(1).unwrap().as_str(),"solve"|"joined-solve");','let integrated=true;')
    solve.write_text(fixture[:fixture.index('    } else {\n        let choices')]+fixture[fixture.index('    }\n    (start.elapsed'):])
    run('rustc',solve,*flags,'-o',work/'solve',cwd=rust)
    os.chdir(root/'frame')
    measure(run,work/'solve','section-flow')
    measure(run,exe,'section-frame')
