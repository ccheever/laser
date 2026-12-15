from pathlib import Path
import shutil, hashlib

def link(src, scratch):
    # Generated unsafe C calls are confined to a separate crate. Keep forbid(unsafe_code).
    abi=src.parent.parent/'wgpu-ffi'
    abi.mkdir()
    shutil.copy(scratch/'abi/wgpu.rs',abi/'lib.rs')
    # Other scratch workspaces can contribute stale native search paths.
    lib='wg_'+hashlib.sha256((scratch/'libwg.a').read_bytes()).hexdigest()[:20]
    package='wgpu-ffi-'+lib+'-'+scratch.name+'-'+abi.parent.name
    shutil.copy(scratch/'libwg.a',abi/('lib'+lib+'.a'))
    (abi/'Cargo.toml').write_text('[package]\nname="'+package+'"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="lib.rs"\n')
    (abi/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));println!("cargo:rustc-link-lib=static='+lib+'");println!("cargo:rerun-if-changed=lib'+lib+'.a");}')
    with (src.parent/'Cargo.toml').open('a') as f: f.write('\n[dependencies.wgpu-ffi]\npackage="'+package+'"\npath="../wgpu-ffi"\n')
    lock=abi.parent/'Cargo.lock'
    text=lock.read_text()
    start=text.index('name = "exact-gpu-wgpu"')
    j=text.index('\n]',start)
    lock.write_text(text[:j]+'\n "'+package+'",'+text[j:]+'\n[[package]]\nname = "'+package+'"\nversion = "0.1.0"\n')
    with (src/'lib.rs').open('a') as f: f.write('\nuse wgpu_ffi as k;\n')

def watch(gpu):
    import re
    p=gpu/'wgpu-ffi/lib.rs'
    source=p.read_text()
    from decisions import perturb
    def observe(m):
        guard='\n    if super::bypass("'+m[1]+'") {return Err(LaserError::ContractViolation);}'
        return m[0].replace('{\n','{'+guard+'\n',1)+'\n    super::observed("'+m[1]+'");'+perturb(m[1])
    source,n=re.subn(r'pub fn ((?:wg|gd)_\w+)\([^\n]+\n(?:[^\n]*\n)*?    LaserError::from_status\(st\)\?;',observe,source)
    assert n==len(re.findall(r'pub fn (?:wg|gd)_',source)),n
    p.write_text(source+'\n'+Path('oracle/adapter/watch.rs').read_text())
