
#[cfg(test)]
#[test]
fn te_projection_generated() {
    use engine_k::{TePrepareProjection,te_prepare_span,te_prepare_glyph};
    println!("float cases {}",te_float_cases());
    let mut seed=1186004u32;
    let mut draw=|| {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as usize
    };
    let alphabet=['a','\t','\n',' ','é','ش','א','\u{200e}','\u{301}','β','𠮷','🦋','\u{ad}'];
    let mut compared=0;
    for i in 0..4096 {
        let n=if i==0 {1025} else {draw()%48};
        let s:String=(0..n).map(|_|alphabet[draw()%alphabet.len()]).collect();
        let style=TextStyle{white_space:WhiteSpace::Pre,..Default::default()};
        let flow=whitespace::phase_one(&Items::plain(&s),&[style]);
        let bytes=flow.text.as_bytes();
        let mut pen=TePrepareProjection::default();
        let mut widths=vec![0.;flow.cells.len()];
        let mut stock=widths.clone();
        for _ in 0..256 {
            let a=draw()%(bytes.len()+1);
            let b=draw()%(bytes.len()+1);
            let start=a.min(b);
            let end=a.max(b);
            let got=te_prepare_span(&mut pen,bytes,widths.len() as u32,start as u32,end as u32).unwrap();
            let first=flow.index(start);
            let last=flow.index(end);
            assert_eq!((got.start,got.count),(first as u32,(last-first)as u32),"{s:?} {start}..{end}");
            let delta=(draw() as i32) as f64/64.;
            let at=flow.index(a);
            if at<stock.len() { stock[at]+=delta; }
            let ok=te_prepare_glyph(&mut pen,bytes,&mut widths,a as u32,delta).unwrap();
            assert_eq!(ok,at<stock.len(),"{s:?} {a}");
            assert_eq!(widths,stock,"{s:?} {a}");
            compared+=1;
        }
    }
    println!("projections {compared}");
}
