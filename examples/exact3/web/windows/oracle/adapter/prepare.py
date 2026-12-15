from pathlib import Path
import os,shutil,subprocess

def install(tree, work, rust):
    if not (tree/'Cargo.toml').exists():
        shutil.copytree(rust,tree,symlinks=True,dirs_exist_ok=True,ignore=shutil.ignore_patterns('.git','target'))
    adapter=Path(__file__).resolve().parent
    src=tree/'web/src'
    def read(name):return (rust/'web/src'/(name+'.rs')).read_text()
    lib=read('lib').replace('#![forbid(unsafe_code)]','#![forbid(unsafe_code)]\nextern crate windows_k;')
    (src/'lib.rs').write_text(lib)
    build=(rust/'web/build.rs').read_text()
    (tree/'web/build.rs').write_text(build.replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}",env!("WINDOWS_LIB"));
    println!("cargo:rerun-if-changed={}/libwindows_k.rlib",env!("WINDOWS_LIB"));'''))
    shutil.copy(adapter/'reach.rs',src)
    s=read('list_window')
    s=s[:s.index('        let visible =')]+'''        crate::windows_k::web_window_cold_count(self.pitch,self.port.unwrap_or(0.),count.try_into().unwrap()).unwrap() as usize
    }

'''+s[s.index('    pub fn row_fields'):]
    s=s[:s.index('    let counter = |body|')]+(adapter/'window.rs').read_text()+s[s.index('#[cfg(test)]'):]
    (src/'list_window.rs').write_text(s)
    s=read('list_window_lazy')
    s=s[:s.index('pub(super) struct LazyParts')]+s[s.index('pub(super) fn classify'):s.index('pub(super) fn parts')]+s[s.index('#[cfg(test)]'):]
    (src/'list_window_lazy.rs').write_text(s)
    s=read('grouped')
    s=(s[:s.index('fn symbol(')]+s[s.index('pub(crate) fn symbol_mark'):s.index('pub(crate) fn row(')]
       +s[s.index('pub(crate) fn document_sheet'):s.index('fn stylesheet(')]
       +s[s.index('fn marked('):s.index('/// A bit per possible')]+(adapter/'grouped.rs').read_text())
    (src/'grouped.rs').write_text(s)
    s=read('height_drag')
    s=(s[:s.index('pub(crate) fn releases')]+s[s.index('pub(crate) fn admit'):s.index('fn shape(')]
       +s[s.index('fn literal'):s.index('fn ancestors')]+s[s.index('fn parent'):s.index('fn spring_segments')]
       +(adapter/'height.rs').read_text())
    (src/'height_drag.rs').write_text(s)
    os.environ.update(WINDOWS_LIB=str(work),BINDINGS=str(work/'windows.rs'))
    subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','windows_k','-O',
        '-L','native='+str(work),'-lstatic=windows',adapter/'lib.rs','-o',work/'libwindows_k.rlib'],check=True)

if __name__=='__main__':
    work=Path(os.environ['TMPDIR'])
    install(work/'linked',work,Path(os.environ['RUST_TREE']))
