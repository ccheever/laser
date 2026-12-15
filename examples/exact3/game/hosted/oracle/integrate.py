from pathlib import Path
import hashlib, re, shutil
def prepare(game,work):
    dst=game/'hosted/src'
    shutil.rmtree(dst)
    shutil.copytree('oracle/adapter',dst)
    shutil.copyfile(work/'abi/hosted.rs',dst/'k.rs')
    slots=['#![allow(dead_code)]','pub type Slots=[u64;WORLD];']
    for k,v in re.findall(r'const HW_(\w+): u32=(\d+)',Path('types.lsrk').read_text()):
        if k=='VIEW':slots.append(f'pub const VIEW:super::ViewId=super::ViewId({v});')
        else:slots.append(f'pub const {k}:usize={v};')
    for k,v in re.findall(r'const HW_(\w+): Slice\[u8\]=b"([^"]*)"',Path('types.lsrk').read_text()):
        slots.append(f'pub const {k}:&str="{v}";')
    limit=re.search(r'const HW_MAX_TIMING_SAMPLES: u64=(\d+)',Path('observer.lsrk').read_text())[1]
    slots.append(f'pub const MAX_TIMING_SAMPLES:usize={limit};')
    (dst/'slots.rs').write_text('\n'.join(slots))
    # Cargo can reuse a build script across different scratch workspaces
    # for the same package. Resolve its directory at execution, and bind
    # the adapter to the content of this exact native archive.
    archive = work/'libhosted.a'
    name = "hosted_" + hashlib.sha256(archive.read_bytes()).hexdigest()[:16]
    lib = dst/'lib.rs'
    lib.write_text(lib.read_text().replace('name = "hosted"', f'name = "{name}"'))
    shutil.copyfile(archive, game/'hosted'/('lib'+name+'.a'))
    manifest = game/'hosted/Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[package]', f'[package]\nbuild = "{name}.rs"', 1))
    (game/'hosted'/(name+'.rs')).write_text("""fn main() {
        let path = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        println!("cargo:rustc-link-search=native={path}");
        println!("cargo:rerun-if-changed=libARCHIVE.a");
    }""".replace('ARCHIVE',name))
