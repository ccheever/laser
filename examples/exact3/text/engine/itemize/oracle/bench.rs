#[cfg(test)]
#[test]
fn te_itemize_bench() {
    use std::{hint::black_box, time::Instant};
    let n=32768u32;
    let run=Run{bytes:0..n as usize,level:BidiLevel(1),script:exact_text_tables::Script::Arabic,font:FontId(1),style:0};
    let glyphs=(0..n).rev().map(|i|Glyph{id:i,advance:1.,x_offset:0.,y_offset:0.,cluster:i&!1}).collect();
    let reply=ShapedRun{glyphs,font:FontId(2),unsafe_to_break:Some(vec![false;16384].into()),unsafe_to_concat:Some((0..16384).map(|i|i%3==0).collect())};
    let expected=(0..=n).step_by(2).collect::<Vec<_>>();
    let safe=SafeBits::Heap((0..256).map(|i|(0..64).fold(0u64,|acc,j|acc|((((64*i+j)%3!=0)as u64)<<j))).collect());
    let start=Instant::now();
    for _ in 0..50 {
        let c=CachedRun::new(black_box(run.clone()),black_box(reply.clone()));
        assert_eq!(c.clusters.as_deref(),Some(expected.as_slice()));
        assert_eq!(c.safe,safe);
        assert_eq!(c.glyphs,reply.glyphs);
    }
    println!("CACHE_NS {}",start.elapsed().as_nanos());
}
