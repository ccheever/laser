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
    lib=root/'src/lib.rs'
    text=lib.read_text()
    assert text.count('pub fn diagnostic(')==1
    lib.write_text(text.replace('pub fn diagnostic(', 'fn storage_opaque(')
                   +'\n'+(here/'diagnostic.inc').read_text())
    entry=root/'k_build.rs'
    text=entry.read_text()
    start=text.index('    loop {')
    end=text.index('        match task.op',start)
    step="""    let mut buffer = vec![0u8; 8];
    loop {
        let n = laser_style::ks_storage_file(
            u32::from(failure.is_some()), &mut task, &mut buffer,
        ).unwrap();
        if n < -1 {
            buffer.resize(usize::try_from(-2 - n).unwrap(), 0);
            continue;
        }
        let first = task.first as usize;
        let path = std::str::from_utf8(&buffer[first..first + usize::try_from(n).unwrap()]).unwrap();
"""
    entry.write_text(text[:start]+step+text[end:].replace('path(key)','path'))
    for dest in (build/'host.rs',root/'examples/raw.inc'):
        sizes['raw_adapter'](dest)
    for dest in (build/'cold.rs',build/'validate.rs',build/'defaults.rs',root/'examples/driver.inc'):
        dest.write_text(sizes['checked_result'](dest.read_text()))
    for name in ('inherited','loans','domain','decode','encode','read','words','dynamic'):
        shutil.copyfile(here/(name+'.inc'),build/(name+'.inc'))
    position=root/'src/position_try.rs'
    with position.open('a') as out:
        out.write("""
impl PositionTryFallbacks {
    pub(crate) fn storage_bytes(&self) -> &[u8] { &self.0 }
}
""")
    diff=build/'diff_adapter.inc'
    previous='self.get(id) != patch.get(id)'
    assert diff.read_text().count(previous)==1
    diff.write_text(diff.read_text().replace(previous,'storage_different(id, self, patch)'))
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
    bind_messages(dest)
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
                let (live, a) = crate::storage_fields(self, id, &old);
                let (patch, b) = crate::storage_fields(&patch, id, &new);
                action = laser_style::ks_storage_set_fields(
                    id.bit(), &self.mask.words, live, patch, &a, &b, &mut selected.words,
                ).unwrap();
            }
        }
        match action {
            0 => false,
            2 => { self.k_copy_values(&patch, selected); true }
            _ => unreachable!(),
        }"""
    path.write_text(text[:start]+body+text[end:]+'\n'+(here/'resolve.inc').read_text())


def bind_messages(dest):
    # These three typed sources are available only after the colors and
    # roles writers have installed their diagnostic call sites.
    import re
    style=dest/'kernel/style/src/style'
    for file,prefix,args in [
        ('roles/session.rs','exact: a role resolved at','0, at.file(), at.line(), at.column()'),
        ('wide/reclaim.rs','exact: the wide colour table is full','1, text, 0, 0'),
        ('wide/reclaim.rs','exact: wide colour {id:#06x}','2, "", u32::from(id), 0'),
    ]:
        path=style/file
        expr=r'crate::diagnostic\(format_args!\(\s*"'+re.escape(prefix)+r'[^"]*"\s*\)\);'
        text,n=re.subn(expr,'crate::storage_diagnostic('+args+');',path.read_text())
        assert n==1,(path,prefix)
        path.write_text(text)
