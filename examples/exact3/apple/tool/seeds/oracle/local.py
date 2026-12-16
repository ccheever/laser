from bootstrap import w
from pathlib import Path
import os,shutil,subprocess

def run():
    project=w/'local'
    shutil.copytree('oracle/bench',project,dirs_exist_ok=True)
    src=project/'src'
    src.mkdir(exist_ok=True)
    for p in ['wire.rs','wide.rs','names.rs','seed_patches.rs']:
        shutil.copyfile('oracle/adapter/'+p,src/p)
    shutil.copyfile('oracle/adapter/build.rs',project/'build.rs')
    env=dict(os.environ,SEEDS_WORK=str(w),CARGO_TARGET_DIR=str(w/'quick'))
    for name in ['rust','k','paged']:
        if name=='paged':
            p=src/'seed_patches.rs'
            needle='const SINGLE: usize = u32::MAX as usize;'
            assert needle in p.read_text()
            p.write_text(p.read_text().replace(needle,'const SINGLE: usize = 31;'))
        source=Path(os.environ['RUST_TREE'])/'apple/tool/src/build/seed_patches.rs' if name=='rust' else src/'seed_patches.rs'
        (src/'lib.rs').write_text('pub type Result<T>=std::result::Result<T,String>;\npub fn root()->std::path::PathBuf { std::path::PathBuf::from(env!("RUST_TREE")) }\n'+f'pub mod build {{ #[path="{source}"] pub mod seed_patches; }}\n')
        shutil.copyfile('oracle/stage.rs',src/'main.rs')
        with (w/(name+'.txt')).open('w') as output:
            subprocess.run(['cargo','build','--locked','--offline','--manifest-path','local/Cargo.toml'],env=env,cwd=w,check=True)
            subprocess.run([w/'quick/debug/exact-apple-tool'],env=env,cwd=w,stdout=output,check=True,timeout=90)
    assert (w/'paged.txt').read_bytes()==(w/'rust.txt').read_bytes()
    for a,b in zip((w/'rust.txt').read_text().splitlines(),(w/'k.txt').read_text().splitlines()):
        if a!=b: print(a[:140],b[:140])
    assert (w/'rust.txt').read_bytes()==(w/'k.txt').read_bytes()

if __name__=='__main__': run()
