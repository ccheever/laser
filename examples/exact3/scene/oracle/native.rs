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
    traits();
    std::fs::write("tabs.bin",[]).unwrap();
    unvisited_tab_does_not_cover_the_selected_outlet();
    seeded_pending_entry_in_the_selected_outlet_covers_it();
}

fn traits(){
    let words:&[&[&str]]=include!(concat!(env!("TMPDIR"),"/traits.rs"));
    let funcs:[fn(&str)->Result<u32,String>;5]=[native_command,field_capitalization,field_content,field_keyboard,field_returnkey];
    let mut f=std::fs::File::create("traits.bin").unwrap();
    let mut seed=81u32;
    for (i,items) in words.iter().enumerate() {
        for v in items.iter().copied().chain([""," ","none\u{a0}","🍰"]) {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            for s in [v.into(),v.to_ascii_uppercase(),format!("{v}{seed}")] {
                f.write_all(&(i as u32).to_le_bytes()).unwrap();
                f.write_all(&(s.len() as u32).to_le_bytes()).unwrap();
                f.write_all(s.as_bytes()).unwrap();
                f.write_all(&funcs[i](&s).unwrap_or(u32::MAX).to_le_bytes()).unwrap();
            }
        }
    }
}
