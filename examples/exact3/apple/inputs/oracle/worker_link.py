"""Build the published engine/worker K port in a second integration pass."""
import importlib.util
import os
from pathlib import Path

def compile_worker(run,tree,root,flags,libs):
    vendor=Path('vendor/engine/worker').resolve()
    spec=importlib.util.spec_from_file_location('ew_install',vendor/'oracle/adapter/install.py')
    installer=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(installer)
    work=root/'worker-overlay'
    path=work/'engine/worker/src'
    path.mkdir(exist_ok=True,parents=True)
    abi=work/'abi'
    abi.mkdir(exist_ok=True)
    (abi/'worker.rs').write_bytes((root/'fixture_abi/fixture.rs').read_bytes())
    here=Path.cwd()
    try:
        os.chdir(vendor)
        installer.install(work,work,tree)
    finally:
        os.chdir(here)
    library=work/'libexact_engine_worker.rlib'
    run('rustc','--crate-type=rlib','--crate-name','exact_engine_worker','--edition=2021',
        '--extern','exact_engine_api='+libs['exact_engine_api'],*flags,path/'lib.rs','-o',library)
    return str(library)
