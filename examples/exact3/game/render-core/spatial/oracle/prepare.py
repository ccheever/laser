"""Marshal the Rust record directory, observer callbacks and queue allocation."""
from pathlib import Path
import shutil

def install(src):
    for f in ['cell.rs','geometry.rs']:
        shutil.copyfile(Path(__file__).with_name(f),src/'spatial'/f)

    path=src/'spatial/store.rs'
    s=path.read_text()
    s=s.replace('vec![false; table.bounds.len()]','vec![0u8; table.bounds.len()]')
    s=s.replace('arrived[at] = true','arrived[at] = 1')
    s=s.replace('arrived.get(self.spatial().unwrap().ids[i] as usize) == Some(&true)',
                'k::rc_arrived(self.spatial().unwrap().ids[i],&arrived).unwrap()')
    s=s.replace('row.record.sort & !u64::from(u32::MAX) | u64::from(code)',
                'k::rc_spatial_sort(row.record.sort,code).unwrap()')
    path.write_text(s+'\nuse crate::rc_native as k;\n')

    path=src/'spatial.rs'
    s=path.read_text().replace('entry.0 .0 >> 31','k::rc_band_key(entry.0 .0).unwrap()')
    s=s.replace('let mut run = None;', 'let mut run = 0u64;')
    s=s[:s.index('                if span.0 < span.1')]+'''                let step=k::rc_span_step(run,span.0,span.1,span.0<span.1 && visible(band)).unwrap();
                if step as u32 != 0 {self.emit(&mut output,(step as u32-1,span.0));}
                run=step>>32;
'''+s[s.index('                lo = hi;'):]
    s=s.replace('if let Some(start) = run {','if run!=0 {let start=run as u32-1;')
    s=s[:s.index('struct Pending {')]+'''struct Pending(u32);
impl Pending {
    fn change(&mut self, slot:usize, set:bool)->bool{
        let old=self.0;
        self.0=k::rc_pending(old,slot as u32,set).unwrap();
        old!=self.0
    }
}

'''+s[s.index('pub(crate) struct Spatial {'):]
    s=s.replace('!std::mem::replace(&mut self.pending[i as usize].queued, true)','self.pending[i as usize].change(0,true)')
    s=s.replace('self.pending[index as usize].queued = false','self.pending[index as usize].change(0,false)')
    s=s.replace('self.pending[i as usize].settle[now] = false','self.pending[i as usize].change(1+now,false)')
    s=s.replace('!std::mem::replace(&mut self.pending[i].settle[next], true)','self.pending[i].change(1+next,true)')
    s=s.replace('cell.is_finite() && cell > 0.0','k::rc_width(cell.to_bits()).unwrap()')
    s=s.replace('let had_bound = table.ids[i as usize] != u32::MAX;', 'let edge=k::rc_rebind(table.ids[i as usize],id).unwrap();')
    s=s.replace('if table.ids[i as usize] != id {','if edge!=0 {')
    s=s.replace('if had_bound != bound.is_some() {','if edge>=2 {')
    s=s.replace('self.store.subscribe_bound(i, bound.is_some());','self.store.subscribe_bound(i,edge==3);')
    s=s.replace('(sort & !u64::from(u32::MAX)) | u64::from(s.grid.key(s.bounds[id.2 as usize], pose))',
                'k::rc_spatial_sort(sort,s.grid.key(s.bounds[id.2 as usize],pose)).unwrap()')
    path.write_text(s+'\nuse crate::rc_native as k;\n')
