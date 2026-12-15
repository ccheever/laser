"""Use an isolated workspace. No edits to the checkout or the test ledgers."""
import os
from pathlib import Path
import re
import shutil
import subprocess

PORT=Path(__file__).resolve().parent
ADAPTER=PORT/'adapter'
TARGET=Path(os.environ['CARGO_TARGET_DIR'])
TREE=TARGET/'cp_display_tree'
RUST=Path(os.environ['RUST_TREE'])

def prepare(capture=False):
    if TREE.exists():
        shutil.rmtree(TREE)
    shutil.copytree(RUST,TREE,symlinks=True,ignore=shutil.ignore_patterns('.git','target','node_modules'))
    src=TREE/'engine/core-plan/src'
    for f in ADAPTER.glob('*.rs'):
        if not capture or f.name in ('projection.rs','frames.rs'):
            shutil.copyfile(f,src/f.name)
    if capture:
        (src/'display_bridge.rs').write_text('include!("projection.rs");\ninclude!("frames.rs");\n'+(PORT/'trace.rs').read_text())
        scope=src/'display_scope.rs'
        body=scope.read_text().replace('pub fn display_in_scope<','fn reference_display_in_scope<')
        scope.write_text(body+(PORT/'capture.rs').read_text())
    else:
        with (src/'display_bridge.rs').open('a') as f:
            f.write('\ninclude!("frames.rs");\n')
        with (src.parent/'build.rs').open('a') as f:
            f.write('\n')
        build=src.parent/'build.rs'
        build.write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search=native={}",std::env::var("DISPLAY_ABI").unwrap());
    println!("cargo:rerun-if-env-changed=DISPLAY_ABI");'''))
        if not (ADAPTER/'style_selection.rs').exists():
            st=src/'style_selection.rs'
            st.write_text(st.read_text().replace('guard_in_scope(p, arm, owner)','guard_in_scope(p, arm, owner,true)'))
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod display_bridge;\n')

if __name__=='__main__':
    import sys
    prepare('capture' in sys.argv)
