from pathlib import Path


def change_queries(src,replace):
    path=src/"native/runs/read.rs"
    here=Path(__file__).parent
    text=replace(path.read_text(),"get",(here/"query_one.rs").read_text(),1)
    text=replace(text,"may_hold",(here/"query_may.rs").read_text())
    text=replace(text,"points",(here/"query_points.rs").read_text(),1)
    text=text.replace("""        if ordered {
            window.sort_unstable();
        }""","""        let mut slots=[0;64];
        let slots=&mut slots[..window.len()];
        for (slot,&at) in slots.iter_mut().zip(window.iter()){*slot=at as u64;}
        assert!(k::sw_query_order(slots,!ordered).unwrap());
        for (at,&slot) in window.iter_mut().zip(slots.iter()){*at=slot as usize;}""")
    from adapter.native_range import native_range
    text=native_range(text,replace)
    path.write_text(text)
