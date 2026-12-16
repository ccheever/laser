"""Replace individual functions on the scratch copy only."""
from pathlib import Path
import shutil

here=Path(__file__).resolve().parent


def replace(src, name, body):
    import re
    signature=re.search(r'(?m)^(?:pub(?:\(super\))? )?fn '+name+r'\b',src)
    assert signature,name
    end=src.index('\n}',signature.start())+2
    return src[:signature.start()]+body+src[end:]


def install(src,work):
    gallery=src/'gallery.rs'
    text=replace(gallery.read_text(),'cells','pub use gallery_cells::cells;')
    shutil.copyfile(here/'cells.rs',src/'gallery_cells.rs')
    abi=src/'abi'
    abi.mkdir(exist_ok=True)
    shutil.copyfile(work/'abi/cells.rs',abi/'cells.rs')
    gallery.write_text(text+'\n#[path="gallery_cells.rs"] mod gallery_cells;\n')
    # Link against generated native archives without editing the lockfile.
    build=src.parent/'build.rs'
    body=build.read_text() if build.exists() else 'fn main() {}'
    assert 'fn main()' in body
    build.write_text(body.replace('fn main()', 'fn original_main()',1)+'''
fn main() {
    original_main();
    println!("cargo:rustc-link-search=native={}","'''+str(work)+'''");
    println!("cargo:rustc-link-lib=static=cells");
}
''')
