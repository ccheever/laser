"""Install hand-written boundary shims only on the scratch copy."""
from pathlib import Path
import shutil
import re
import subprocess

here=Path(__file__).resolve().parent


def replace(src, name, body):
    signature=re.search(r'(?m)^(?:pub(?:\(super\))? )?fn '+name+r'\b',src)
    assert signature,name
    end=src.index('\n}',signature.start())+2
    return src[:signature.start()]+body+src[end:]


def install(src,work):
    gallery=src/'gallery.rs'
    text=replace(gallery.read_text(),'cells','pub use gallery_cells::cells;')
    cells=(here/'cells.rs').read_text().split('mod cell_abi;')[1]
    (src/'gallery_cells.rs').write_text('use cli_k::cells as cell_abi;'+cells)
    abi=src/'abi'
    abi.mkdir(exist_ok=True)
    modules=['cells','inert','handler','actions','previews']
    preview=src/'previews.rs'
    options=(here/'preview_options.rs').read_text()
    body=replace(preview.read_text(),'parse_preview_options',options)
    body=body.replace('p.name.contains(f)','kpreview::cli_preview_match(p.name.as_bytes(),f.as_bytes()).unwrap()')
    preview.write_text(body+'\nuse cli_k::previews as kpreview;\n')
    shutil.copyfile(here/'inert.rs',src/'gallery/inert.rs')
    shutil.copyfile(here/'tree.rs',abi/'tree.rs')
    (abi/'mod.rs').write_text('pub use cli_k::{inert,actions,handler};\npub mod tree;\n')
    gallery.write_text(text+'\n#[path="gallery_cells.rs"] mod gallery_cells;\n#[path="abi/mod.rs"] mod bridge;\n')
    bridge=work/'link.rs'
    bridge.write_text(''.join(f'#[path="abi/{m}.rs"] pub mod {m};\n' for m in modules))
    subprocess.run(['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib',
                    '-O','link.rs','-Lnative=.',*['-lstatic='+m for m in modules],
                    '-o','libcli_k.rlib'],cwd=work,check=True)
