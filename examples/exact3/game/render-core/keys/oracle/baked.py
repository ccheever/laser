"""Exercise the unchanged hourly probe against an archive without shader text."""
from pathlib import Path
import os
import re
import subprocess
import sys


def metal_tools():
    """Use the Rust build's tool overrides if Xcode misses an installed asset."""
    if sys.platform != 'darwin':
        return
    if 'EXACT_METAL_TOOLCHAIN' not in os.environ:
        probe = subprocess.run(['xcrun','--sdk','macosx','metal','--version'],
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if probe.returncode == 0:
            return
        # Xcode can change while the previous Apple component is still
        # mounted. Only consider sealed, read-only Metal toolchain volumes.
        candidates = []
        for line in subprocess.check_output(['mount'], text=True).splitlines():
            device, _, info = line.partition(' on ')
            volume, _, flags = info.rpartition(' (')
            if not Path(volume).name.startswith('com.apple.MobileAsset.MetalToolchain-'):
                continue
            if not {'sealed','read-only','local'} <= set(flags.rstrip(')').split(', ')):
                continue
            tools = Path(volume)/'Metal.xctoolchain/usr/bin'
            if all(os.access(tools/name, os.X_OK) for name in ('metal','metallib')):
                candidates.append(tools)
        if not candidates:
            raise RuntimeError('Metal tools unavailable. Set EXACT_METAL_TOOLCHAIN for the baked probe.')
        os.environ['EXACT_METAL_TOOLCHAIN'] = str(max(candidates))
    if 'EXACT_METAL_SDK_MACOSX' not in os.environ:
        os.environ['EXACT_METAL_SDK_MACOSX'] = subprocess.check_output(
            ['xcrun','--sdk','macosx','--show-sdk-path'], text=True).strip()
    version = subprocess.check_output([Path(os.environ['EXACT_METAL_TOOLCHAIN'])/'metal','--version'],
                                      text=True).splitlines()[0]
    print('Baked probe using', version, flush=True)


def check(run,work,overlay,laser,log):
    metal_tools()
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
