use exact_scene::*;
use std::io::Write;
include!(concat!(env!("TMPDIR"), "/tabs.rs"));

fn capture(t:&Tables) {
    record_tab(t);
    let mut pressable=t.clone();
    pressable.items[1].node.flags=flag::PRESSABLE;
    record_tab(&pressable);
}

fn record_tab(t:&Tables) {
    let mut snapshot = Snapshot::default();
    let r=Producer::new(1,1).unwrap().next(t.clone()).unwrap().unwrap();
    snapshot.apply(&r).unwrap();
    let mut out = std::fs::OpenOptions::new().append(true).create(true).open("tabs.bin").unwrap();
    let data=node_packet(&r);
    word(&mut out,data.len() as u32);
    out.write_all(&data).unwrap();
    word(&mut out,1);
    word(&mut out,t.sides.entries.len() as u32);
    for (e,_) in t.sides.entries.values() {
        for word in [e.visit,e.node as u64 | (e.outlet as u64)<<32,e.order as u64 | (e.column as u64)<<32,
                     e.modal_group as u64 | (e.presentation as u64)<<32,e.presented_stack as u64] {
            out.write_all(&word.to_le_bytes()).unwrap();
        }
    }
    out.write_all(&[snapshot.inert(1) as u8]).unwrap();
    for (revision,generation) in [(1,1),(2,1),(1,2)] {
        let target=Target{node:1,revision,generation};
        let reason=match snapshot.resolve(&target){
            Ok(1)=>0,
            Err(s) if s.contains("inert")=>23,
            Err(s) if s.contains("takes no input")=>24,
            Err(s) if s.contains("ahead of")=>21,
            Err(s) if s.contains("was rebound")=>11,
            bad=>panic!("{bad:?}"),
        };
        out.write_all(&[reason]).unwrap();
    }
}

fn main() {
    traits();
    std::fs::write("refresh.bin",[]).unwrap();
    refresh_flags_outside_valid_bitmask_are_refused();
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

include!(concat!(env!("TMPDIR"),"/refresh_cases.rs"));
fn capture_refresh(r:&Revision,reset:bool) {
    let mut f=std::fs::OpenOptions::new().create(true).append(true).open("refresh.bin").unwrap();
    let data=node_packet(r);
    word(&mut f,data.len() as u32);
    f.write_all(&data).unwrap();
    let mut put=|n:u32|f.write_all(&n.to_le_bytes()).unwrap();
    put(reset as u32);
    put(r.refreshes.len() as u32);
    for v in &r.refreshes{put(v.node);put(v.flags)}
    let mut snapshot=Snapshot::default();
    if !reset {
        let first=Producer::new(1,1).unwrap().next(row_a()).unwrap().unwrap();
        snapshot.apply(&first).unwrap();
    }
    let status=snapshot.apply(r);
    put(status.is_err() as u32);
    put(snapshot.header.revision as u32);
    put(snapshot.row::<Refresh>(4).map_or(0,|(v,_)|v.flags));
}

    fn word(w:&mut impl Write,n:u32){w.write_all(&n.to_le_bytes()).unwrap()}
    fn wide(w:&mut impl Write,n:u64){w.write_all(&n.to_le_bytes()).unwrap()}
fn node_packet(r:&Revision)->Vec<u8>{
    let mut data=Vec::new();
        let h=r.header;
        for v in [h.session,h.revision,h.base] {wide(&mut data,v)}
        for v in [h.schema,h.generation,h.whole,h.roots,r.nodes.len() as u32,r.removals.len() as u32,
                  r.children.len() as u32,r.texts.len() as u32] {word(&mut data,v)}
        for n in &r.nodes {
            for v in [n.node,n.generation,n.flags,n.children_offset,n.children_count] {word(&mut data,v)}
        }
        for rem in &r.removals {word(&mut data,rem.table);wide(&mut data,rem.key)}
        for &id in &r.children {word(&mut data,id)}
        for text in &r.texts {
            for v in [text.node,text.text_offset,text.text_count] {word(&mut data,v)}
        }
        data.write_all(&r.utf8).unwrap();
    data
}
