use exact_scene::*;
use std::io::Write;
include!(concat!(env!("TMPDIR"), "/tabs.rs"));

fn capture(t:&Tables) {
    let mut snapshot = Snapshot::default();
    snapshot.apply(&Producer::new(1,1).unwrap().next(t.clone()).unwrap().unwrap()).unwrap();
    let mut out = std::fs::OpenOptions::new().append(true).create(true).open("tabs.bin").unwrap();
    for (e,_) in t.sides.entries.values() {
        for word in [e.visit,e.node as u64 | (e.outlet as u64)<<32,e.order as u64 | (e.column as u64)<<32,
                     e.modal_group as u64 | (e.presentation as u64)<<32,e.presented_stack as u64] {
            out.write_all(&word.to_le_bytes()).unwrap();
        }
    }
    out.write_all(&[snapshot.inert(1) as u8]).unwrap();
}

fn main() {
    std::fs::write("tabs.bin",[]).unwrap();
    unvisited_tab_does_not_cover_the_selected_outlet();
    seeded_pending_entry_in_the_selected_outlet_covers_it();
}
