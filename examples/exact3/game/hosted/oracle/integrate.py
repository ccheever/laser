from pathlib import Path
import re,shutil,os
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
    shutil.copyfile(work/'libhosted.a',game/'hosted/libhosted.a')
    manifest=game/'hosted/Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[package]', '[package]\nbuild = "klink.rs"',1))
    (game/'hosted/klink.rs').write_text('''fn main(){
        println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));
        println!("cargo:rerun-if-changed=libhosted.a");
    }''')
