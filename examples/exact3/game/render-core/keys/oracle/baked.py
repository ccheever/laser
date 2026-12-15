"""Exercise the unchanged hourly probe against an archive without shader text."""
from pathlib import Path
import os
import re
def check(run,work,overlay,laser,log):
    # Both filename ranges are private to the non-baked profile.
    src=(work/'joined.lsrk').read_text()
    for unit in ('prelude','shader'):
        part=(Path(__file__).parent.parent/(unit+'.lsrk')).read_text().rstrip()
        assert src.count(part)==1
        src=src.replace(part,'')
    splice=Path(__file__).resolve().parents[2]/'producer/splice.lsrk'
    if splice.is_file():
        part=splice.read_text().rstrip()
        assert src.count(part)==1
        src=src.replace(part,'')
    (work/'baked.lsrk').write_text(src)
    run(laser,'build','baked.lsrk','--release','--lean','--emit-abi','baked-abi','--static-lib','libbaked.a')
    lib=(overlay/'game/render-core/src/lib.rs').read_text()
    name=re.search(r'extern crate (rc_ffi_\w+) as rc_native;',lib)[1]
    deps=work/'baked-deps'
    deps.mkdir()
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name',name,
        work/'baked-abi/baked.rs','-Lnative='+str(work),'-lstatic=baked','-o',deps/f'lib{name}.rlib',cwd=overlay/'game')
    # The original probe replaces RUSTFLAGS for both child cargo calls.
    # Supply the search path to rustc without replacing either flag set.
    wrapper=work/'baked-rustc'
    wrapper.write_text("""#!/usr/bin/env python3
import os,sys
from pathlib import Path
args=sys.argv[1:]
if '--crate-name' in args:
    args+=['-L'+str(Path(__file__).parent/'baked-deps')]
os.execvp(args[0],args)
""")
    wrapper.chmod(0o755)
    binary=re.search(r'Running tests/baked_warnings.rs \((.*)\)',log)[1]
    old=os.environ.get('RUSTC_WRAPPER')
    try:
        os.environ['RUSTC_WRAPPER']=str(wrapper)
        text=run(binary,'--ignored','--exact','baked_shaders_compile_clean_and_probe_links_zero_wgsl_or_naga',
                 '--test-threads=1',cwd=overlay/'game/render-core',label='baked.log')
    finally:
        if old is None: del os.environ['RUSTC_WRAPPER']
        else: os.environ['RUSTC_WRAPPER']=old
    assert 'test result: ok. 1 passed' in text
    return 1
