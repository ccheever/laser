"""Keep Cargo's benchmark artifacts isolated from both integration profiles."""
import os,shutil
from pathlib import Path
def bench(work,workspace,run):
    game=workspace('benchmark')
    os.environ['CARGO_TARGET_DIR']=str(work/'benchmark-target')
    os.environ['HW_ABI']=str(work/'abi/hosted.rs')
    dst=game/'hosted'
    (dst/'src/bin').mkdir(exist_ok=True)
    shutil.copyfile('oracle/bench.rs',dst/'src/bin/bench.rs')
    (dst/'build.rs').write_text('''fn main(){
        println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());
        println!("cargo:rerun-if-changed=libhosted.a");
    }''')
    shutil.copyfile(work/'libhosted.a',dst/'libhosted.a')
    print(run('cargo','run','--offline','--locked','--quiet','--release','--features','dev-observer','-p','exact-game-hosted','--bin','bench',cwd=game,log='bench.log'))
