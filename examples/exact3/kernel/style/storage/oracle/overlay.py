"""Install the storage requests before the rows writer binds check_finite."""
from pathlib import Path
import shutil

here = Path(__file__).parent

def apply(dest):
    root=dest/'kernel/style'
    build=root/'k_build'
    # This file is also run by the lead via run_path, outside our sys.path.
    import runpy
    sizes=runpy.run_path(str(here/'limits.py'))
    for dest in (build/'host.rs',root/'examples/raw.inc'):
        sizes['raw_adapter'](dest)
    for dest in (build/'cold.rs',build/'validate.rs',build/'defaults.rs',root/'examples/driver.inc'):
        dest.write_text(sizes['checked_result'](dest.read_text()))
    for name in ('inherited','domain','decode','encode','read','words','dynamic'):
        shutil.copyfile(here/(name+'.inc'),build/(name+'.inc'))
    transfer=build/'transfer_adapter.inc'
    original='self.relative.copy(&from.relative, mask);'
    assert transfer.read_text().count(original)==1
    transfer.write_text(transfer.read_text().replace(original,
        'storage_relative(&mut self.relative, &from.relative, mask);'))
    with (build/'words.inc').open('a') as out:
        out.write((here/'relative.inc').read_text())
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
