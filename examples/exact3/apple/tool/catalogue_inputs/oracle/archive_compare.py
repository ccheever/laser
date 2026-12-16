from pathlib import Path
import os
def prepare(w):
    src=Path(os.environ['RUST_TREE'])/'apple/tool/src/build'
    vectors=(src/'vectors.rs').read_text().split('pub(super) fn swift(')[0]
    recipe=(src/'catalogue_recipe.rs').read_text().split('pub(super) fn declared_build_environment')[0]
    (w/'archive_support.rs').write_text('mod catalogue {\n'+recipe+'}\nmod vectors {\n'+vectors+'}\nfn strings(values:&[&str])->Vec<String>{values.iter().map(|v|v.to_string()).collect()}\n')
if __name__=='__main__': prepare(Path(os.environ['W']))

def benchmark(w):
    import subprocess
    prepare(w)
    source=Path('oracle/archive_compare.rs').read_text().split('fn verify_name')[0]
    source=source.replace('adapter/bridge.rs',str(Path('oracle/adapter/bridge.rs').resolve()))
    source=source.replace('adapter/archive.rs',str(Path('oracle/adapter/archive.rs').resolve()))
    path=w/'archive_bench.rs'
    path.write_text(source+Path('oracle/archive_bench.rs').read_text())
    subprocess.run(['rustc','--edition=2021','-O',path,'-L',w,'-lstatic=catalogue','-o',w/'archive_bench'],check=True)
