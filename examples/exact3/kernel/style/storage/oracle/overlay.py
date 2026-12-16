"""Install the storage requests before the rows writer binds check_finite."""
from pathlib import Path
import shutil

here = Path(__file__).parent

def apply(dest):
    root=dest/'kernel/style'
    build=root/'k_build'
    for name in ('inherited','domain','decode','encode','read','words','dynamic'):
        shutil.copyfile(here/(name+'.inc'),build/(name+'.inc'))
    path=build/'mask_overlay.rs'
    text=path.read_text()
    marker='    text.push_str(include_str!("mask_adapter.inc"));'
    assert text.count(marker)==1
    text=text.replace(marker,marker+'\n    storage_overlay(&mut text);')
    path.write_text(text+'\n'+(here/'adapter.rs').read_text())
    path=root/'src/style/viewport.rs'
    text=path.read_text()
    assert text.count('k::ks_viewport_unit_basis(')==1
    path.write_text(text.replace('k::ks_viewport_unit_basis(', 'k::ks_storage_basis(')
        .replace('sh.to_bits(),','sh.to_bits(), cfg!(target_arch="x86_64"),'))
