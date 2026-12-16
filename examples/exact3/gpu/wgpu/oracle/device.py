"""Build the live device validator with the wgpu driver in one static archive."""
from pathlib import Path
import os, shutil, subprocess, sys

vendor=Path('vendor/device')
def joint(impl,scratch,run,laser):
    out=scratch/'joint'
    out.mkdir(exist_ok=True)
    for name in ['number.lsrk','fields.lsrk']:
        shutil.copy(Path('vendor/base/007')/name,out/name)
    shutil.copy('types.lsrk',out)
    shutil.copy('queue_types.lsrk',out)
    shutil.copy('job_types.lsrk',out)
    shutil.copy('canvas_types.lsrk',out)
    shutil.copy('window_types.lsrk',out)
    parts=['vendor/base/007/checksum','vendor/base/007/radix','schema','types','lifecycle','pacing',
           'shader','wire','table','commands','bindings','compute','render','errors','validate',
           'recorder','view','javascript','frames','oracle/adapter/import']
    device='\n'.join((vendor/(name+'.lsrk')).read_text() for name in parts)
    typed=(vendor/'types.lsrk').read_text()
    assert impl.count(typed)==1
    src=out/'wgpu.lsrk'
    src.write_text(impl.replace(typed,device))
    return run(laser,'build',src,'--release','--lean','--emit-abi',out/'abi','--static-lib',out/'libwg.a')

def install_device(gpu, scratch):
    work=scratch/'device-overlay'
    if work.exists(): shutil.rmtree(work)
    work.mkdir()
    subprocess.run([sys.executable,'-B','oracle/adapter/install.py'],cwd=vendor,
        env=dict(os.environ,S=str(work),R=str(gpu/'device')),check=True)
    shutil.copytree(work/'integrated/device/src',gpu/'device/src',dirs_exist_ok=True)
    abi=gpu/'wgpu-ffi'
    package=(abi/'Cargo.toml').read_text().split('name="')[1].split('"')[0]
    with (gpu/'device/Cargo.toml').open('a') as f:
        f.write('\n[dependencies.gd_api]\npackage="'+package+'"\npath="../wgpu-ffi"\n')
    lock=gpu/'Cargo.lock'
    key='name = "exact-gpu-device"\nversion = "0.1.0"\n'
    text=lock.read_text()
    assert text.count(key)==1
    lock.write_text(text.replace(key,key+'dependencies = [\n "'+package+'",\n]\n'))
