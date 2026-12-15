from pathlib import Path
import os,shutil
work=Path(os.environ['TMPDIR'])
rust=Path(os.environ['RUST_TREE'])
tree=work/'reference'
def prepare():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src='web/src/bindings.rs'
    update(tree/src,(rust/src).read_text()+'\n#[cfg(test)]\n#[path="bindings_probe.rs"]\nmod bindings_probe;\n')
    update(tree/'web/src/bindings_probe.rs',Path('oracle/harvest.rs').read_text())
def update(path,text):
    if not path.exists() or path.read_text()!=text: path.write_text(text)
if __name__=='__main__':
    prepare()
