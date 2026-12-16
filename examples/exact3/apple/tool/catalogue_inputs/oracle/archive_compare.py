from pathlib import Path
import os
def prepare(w):
    src=Path(os.environ['RUST_TREE'])/'apple/tool/src/build'
    vectors=(src/'vectors.rs').read_text().split('pub(super) fn swift(')[0]
    recipe=(src/'catalogue_recipe.rs').read_text().split('pub(super) fn declared_build_environment')[0]
    (w/'archive_support.rs').write_text('mod catalogue {\n'+recipe+'}\nmod vectors {\n'+vectors+'}\nfn strings(values:&[&str])->Vec<String>{values.iter().map(|v|v.to_string()).collect()}\n')
if __name__=='__main__': prepare(Path(os.environ['W']))
