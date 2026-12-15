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

def observer():
    path=Path('vendor/engine/worker/oracle/calls.py').resolve()
    spec=importlib.util.spec_from_file_location('ew_calls',path)
    calls=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(calls)
    return calls

def counted_library(root,run):
    # The worker's observer instruments its actual generated C definitions.
    # This lane places those definitions in the fixture translation unit.
    import shutil
    calls=observer()
    work=root/'worker-count'
    abi=work/'abi'
    abi.mkdir(exist_ok=True,parents=True)
    original=root/'fixture_abi'
    for header in original.glob('*.h'):
        shutil.copyfile(header,abi/header.name)
    shutil.copyfile(original/'fixture.c',abi/'worker.c')
    here=Path.cwd()
    try:
        os.chdir('vendor/engine/worker')
        out=calls.build(work,run)
    finally:
        os.chdir(here)
    # Link the counted unit with the very same generated dependency modules.
    objects=[]
    for name in ('fields','json','number','pull','radix','text'):
        obj=out/(name+'.o')
        run('clang','-std=c11','-O3','-fno-strict-aliasing','-ffp-contract=off','-fno-fast-math',
            '-I',original,'-c',original/(name+'.c'),'-o',obj)
        objects.append(obj)
    lib=root/'libobserved.a'
    shutil.copyfile(out/'libworker.a',lib)
    run('ar','rcs',lib,*objects)
