"""Marshal the Rust record directory, observer callbacks and queue allocation."""
from pathlib import Path
import shutil

def install(src):
    for f in ['cell.rs','geometry.rs']:
        shutil.copyfile(Path(__file__).with_name(f),src/'spatial'/f)

    path=src/'spatial/store.rs'
    s=path.read_text()
    s=s[:s.index('    pub(crate) fn replace_bound(')]+Path(__file__).with_name('store.rs').read_text()+s[s.index('    pub(crate) fn semantic('):]
    s=s.replace('u32::from_le_bytes(self.order.get(instance).try_into().unwrap())',
                'k::rc_spatial_entry(0, 0, 0, self.order.get(instance)).unwrap().slot')
    s=s[:s.index('        crate::order::Entry(')]+"""        let e = k::rc_spatial_entry(self.record.sort, self.part, index, &[]).unwrap();
        crate::order::Entry((e.sort, self.owner.clone(), e.part as u16), e.slot)
    }
}

"""+s[s.index('#[cfg(all(test, debug_assertions))]'):]
    path.write_text(s+'\nuse crate::rc_native as k;\n')

    path=src/'spatial.rs'
    s=path.read_text()
    s=s[:s.index('impl Band {')]+s[s.index('#[cfg(all(test, debug_assertions))]'):]
    s=s[:s.index('    pub fn touch(')]+Path(__file__).with_name('observer.rs').read_text()+s[s.index('    #[inline]'):]
    s=s[:s.index('            let ends_before')]+Path(__file__).with_name('filter.rs').read_text()+s[s.index('        }\n        spans.clear()'):]
    s=s[:s.index('#[derive(Default)]\nstruct Pending')]+s[s.index('pub(crate) struct Spatial {'):]
    s=s.replace('Vec<Pending>', 'Vec<u32>').replace('Pending::default()', '0')
    s=s[:s.index('impl Spatial {')]+Path(__file__).with_name('queue.rs').read_text()+'\nimpl Spatial {\n'+s[s.index('    pub fn evaluate('):]
    s=s[:s.index('        let next = poses.now()')]+"""        let placement = k::RcPlacement {
            code: p.code, cell: p.cell.is_some() as u32,
            bounds: p.bounds.is_some() as u32, settle: p.settle as u8,
        };
        let slot = k::rc_spatial_place(placement, poses.now() as u32).unwrap();
        if slot != 0 {
            Self::append(&mut self.pending, &mut self.settle[slot as usize - 1], index, slot);
        }
"""+s[s.index('        p.code'):]
    s=s.replace('if i as usize == self.ids.len() {', """let action = k::rc_spatial_observe(&self.ids, i, 0, u32::from(!new), &[], false).unwrap();
        assert_ne!(action, 0);
        if action & 1 != 0 {""").replace('if new {','if action & 2 != 0 {')
    s=s[:s.index('        if self.ids[index')]+"""        let inside = self.cells[index as usize].is_some_and(|c| c.contains(pose));
        if k::rc_spatial_observe(&self.ids, index, 0, 2, &[], inside).unwrap() == 2 {
"""+s[s.index('            self.queue(index);'):]
    import runpy
    s=runpy.run_path(str(Path(__file__).with_name('bounds.py')))['methods'](s)
    s=s.replace('let had_bound = table.ids[i as usize] != u32::MAX;', 'let edge=k::rc_rebind(table.ids[i as usize],id).unwrap();')
    s=s.replace('if table.ids[i as usize] != id {','if edge!=0 {')
    s=s.replace('if had_bound != bound.is_some() {','if edge>=2 {')
    s=s.replace('self.store.subscribe_bound(i, bound.is_some());','self.store.subscribe_bound(i,edge==3);')
    s=s.replace('(sort & !u64::from(u32::MAX)) | u64::from(key as u32)',
                'k::rc_spatial_sort(sort,key as u32).unwrap()')
    path.write_text(s+'\nuse crate::rc_native as k;\n')
