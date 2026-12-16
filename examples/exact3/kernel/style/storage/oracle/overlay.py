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


def bind_resolved(dest):
    # The lead installs its relative provider after the group overlays.
    # Preserve its pixel conversion, admission and typed transfer.
    path=dest/'kernel/style/src/style/k_relative.rs'
    text=path.read_text()
    start=text.index('        let mut result = u32::from(patch.set_dynamic(id, &pixels(id, px)).is_ok());')
    end=text.index('\n    }\n}',start)
    body="""        let admitted = patch.set_dynamic(id, &pixels(id, px)).is_ok();
        let mut action = laser_style::ks_style_props_set_resolved(
            id.bit(), &self.mask.words, u32::from(admitted), &mut selected.words,
        ).unwrap();
        if action == 1 {
            let old = self.get(id);
            let new = patch.get(id);
            action = laser_style::ks_storage_resolve(
                id.bit(), &self.mask.words, storage_resolved_value(id, &old),
                storage_resolved_value(id, &new), &mut selected.words,
            ).unwrap();
            if action == 1 {
                action = laser_style::ks_style_props_set_resolved(
                    id.bit(), &self.mask.words, if old == new { 2 } else { 3 }, &mut selected.words,
                ).unwrap();
            }
        }
        match action {
            0 => false,
            2 => { self.k_copy_values(&patch, selected); true }
            _ => unreachable!(),
        }"""
    path.write_text(text[:start]+body+text[end:]+'\n'+(here/'resolve.inc').read_text())


def bind_flattened(dest):
    # At 9103dc16d5 the calc provider accepts the already resolved node
    # alone. Two callers in the environment overlay use its old signature.
    style=dest/'kernel/style/src/style'
    if 'fn flattened(n: &Node) -> Vec<u64>' not in (style/'calc/bridge.rs').read_text():
        return []
    edits=[]
    for name,before,after in [
        ('env.rs','super::calc::bridge::flattened(n, None)','super::calc::bridge::flattened(n)'),
        ('cells.rs','c.node().expect("resolved comparison tree"),\n                Some(env),',
                    'c.node().expect("resolved comparison tree"),'),
    ]:
        path=style/name
        text=path.read_text()
        if before in text:
            assert text.count(before)==1
            path.write_text(text.replace(before,after))
            edits.append(name)
    return edits
