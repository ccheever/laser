// The stock suites leave these two forwarded methods uncalled.
// Run this example separately so their test counts stay unchanged.
use exact_scene_images::{ImageStyle,scene_audit_count};
mod stock {
    include!(concat!(env!("TMPDIR"),"/stock-facts.rs"));
}
fn main() {
    use std::cell::Cell;
    for initial in [[0,0,0],[1,2,7]] {
        let counts=Cell::new(initial);
        stock::Facts{work:Some(&counts)}.count_input();
        assert_eq!(scene_audit_count(initial),counts.get());
    }
    let bytes=include_bytes!(concat!(env!("SCENE_DIR"),"/oracle/vectors/styles.bin"));
    let mut data=bytes.chunks_exact(4).map(|w|u32::from_le_bytes(w.try_into().unwrap())).peekable();
    let mut records=0;
    while let Some(i)=data.next() {
        let mut word=||data.next().unwrap();
        let tint=[word(),word()];
        let palette=(0..i%6).map(|_|[word(),word(),word()]).collect::<Vec<_>>();
        let row=ImageStyle::for_image(i,i&1,i&2,(i&4!=0).then_some(tint),i&8,i&16,&palette);
        assert_eq!(row.is_some() as u32,word());
        if let Some(s)=row {
            for value in [s.node,s.fit,s.extend,s.tint,s.light,s.dark,s.symbol_ink,s.symbol_rendering,s.palette_count,
                          s.palette_1_light,s.palette_1_dark,s.palette_1_role,s.palette_2_light,s.palette_2_dark,s.palette_2_role,
                          s.palette_3_light,s.palette_3_dark,s.palette_3_role] {
                assert_eq!(value,word());
            }
        }
        records+=1;
    }
    assert!(records>0);
    println!("supplemental image adapter records {records}");
}
