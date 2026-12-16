"""Compare the identical K entry to rustc on the host and optionally ARM64."""
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import struct
import subprocess


def compare(c,here):
    folder=c.work/'zeros'
    if folder.exists():
        shutil.rmtree(folder)
    folder.mkdir()
    original=Path('style_viewport.lsrk').read_text()
    source=folder/'tie.lsrk'
    source.write_text(original[original.index('fn ks_viewport_unit_basis('):
                               original.index('fn ks_viewport_suffix(')]+(here/'basis.lsrk').read_text())
    built=json.loads(c.run(c.laser,'build',source,'--lean','--release','--emit-abi',folder,
                           '--static-lib',folder/'libtie.a','--json'))
    assert built['ok'] and built['verification_mode']=='lean4'
    probe=here/'oracle/zero_probe.rs'
    args=['rustc','--edition=2021','-O','--cfg','storage_compare',probe]
    exe=folder/'host'
    c.run(*args,'-L',folder,'-l','static=tie','-o',exe)
    def checked(bits):
        assert len(bits)==24 and bits[:8]==bits[8:16]==bits[16:],bits
        return dict(rust=bits[:8],viewport=bits[8:16],screen=bits[16:])
    host=checked([int(x) for x in c.run(exe).split()])
    result=dict(host=platform.machine(),native=host,sha256=hashlib.sha256(source.read_bytes()).hexdigest(),
                arm64_emulation='not run (set KS_ANDROID_EMULATOR for the optional cross-check)')
    emulator=os.environ.get('KS_ANDROID_EMULATOR')
    if not emulator:
        return result

    # Compile the actual C emitted by the Lean-checked K build. The guest
    # runs a freestanding probe, with no second implementation of min/max.
    emulator=Path(emulator)
    qemu=emulator/'qemu/linux-x86_64/qemu-system-aarch64-headless'
    target='aarch64-linux-android'
    c.run(*args,'--target='+target,'--cfg','storage_bare','--crate-type=lib','--emit=obj',
          '-o',folder/'probe.o')
    clang=['clang','--target=aarch64-linux-gnu','-c']
    c.run(*clang,here/'oracle/probe_arm64.S','-o',folder/'boot.o')
    c.run(*clang,'-O3','-fno-fast-math','-ffp-contract=off','-fno-strict-aliasing',
          folder/'tie.c','-o',folder/'tie.o')
    c.run('ld.lld','-Ttext=0x40080000','-o',folder/'arm.elf',
          folder/'boot.o',folder/'probe.o',folder/'tie.o')
    c.run('llvm-objcopy','-O','binary',folder/'arm.elf',folder/'arm.bin')
    libs=os.pathsep.join(str(emulator/'lib64'/path) for path in ('.','qt/lib','gles_swiftshader'))
    home=str(folder.resolve())
    env=dict(os.environ,LD_LIBRARY_PATH=libs,ANDROID_EMULATOR_HOME=home,ANDROID_AVD_HOME=home,
             ANDROID_SDK_HOME=home)
    cmd=['-no-window','-gpu','off','-fuchsia','-machine','virt,accel=tcg','-cpu','cortex-a57',
         '-display','none','-serial','file:result.bin','-monitor','none','-nodefaults',
         '-semihosting','-kernel','arm.bin']
    with (folder/'arm.log').open('w') as log:
        subprocess.run([qemu,*cmd],cwd=folder,stdout=log,stderr=log,env=env,check=True,
                       start_new_session=True,timeout=60)
    data=(folder/'result.bin').read_bytes()
    result['arm64_emulation']=dict(runner=qemu.name,args=cmd,rust_target=target,
        clang=c.run('clang','--version').splitlines()[0],sha256=hashlib.sha256(data).hexdigest(),
        **checked(list(struct.unpack('<24I',data))))
    return result
