from pathlib import Path
import re,shutil,os
def prepare(game,work):
    dst=game/'hosted/src'
    shutil.rmtree(dst)
    shutil.copytree('oracle/adapter',dst)
    shutil.copyfile(work/'abi/hosted.rs',dst/'k.rs')
    slots=['#![allow(dead_code)]','pub type Slots=[u64;WORLD];']
    for k,v in re.findall(r'const HW_(\w+): u32=(\d+)',Path('types.lsrk').read_text()):
        if k!='VIEW':slots.append(f'pub const {k}:usize={v};')
    (dst/'slots.rs').write_text('\n'.join(slots))
    shutil.copyfile(work/'libhosted.a',game/'hosted/libhosted.a')
    (game/'hosted/build.rs').write_text('''fn main(){
        println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));
        println!("cargo:rustc-link-lib=static=hosted");
        println!("cargo:rerun-if-changed=libhosted.a");
    }''')
