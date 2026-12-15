fn chart() {
    use exact_sdui_wire::{NumFmt, SeriesPoint};
    println!("pub fn test_sh_chart() -> bool:\n\tvar pts: FixedArray[u64,242]=fixed_new()");
    let points:Vec<_>=(1..=8).map(|i|SeriesPoint{x:i as f64,y:(100*i) as f64}).collect();
    for (i,p) in points.iter().enumerate() {
        println!("\tpts[{}]={}\n\tpts[{}]={}",2*i,p.x.to_bits(),2*i+1,p.y.to_bits());
    }
    for i in 0..6 {
        let c=lower_chart(ChartMark::from_u8(i).unwrap(),0,"revenue",&points,NumFmt::Usd,300.,150.).unwrap();
        println!("\tif not sh_compare_chart(mark: {i}, raw: pts.as_slice().take(16), wire: {}, hits: {}, flags: {}, base: {}): return false",
            literal(&c.wire),literal(c.hit_targets_wire.as_bytes()),c.flags,literal(c.wire_b64.as_bytes()));
    }
    let c=lower_chart(ChartMark::Pie,0,"revenue",&points[..1],NumFmt::Usd,300.,150.).unwrap();
    println!("\tif not sh_compare_chart(mark: 4, raw: pts.as_slice().take(2), wire: {}, hits: {}, flags: {}, base: {}): return false",
        literal(&c.wire),literal(c.hit_targets_wire.as_bytes()),c.flags,literal(c.wire_b64.as_bytes()));
    for (n,w) in [(0,300.),(1,0.),(121,300.),(1,100001.)] {
        let bad=vec![SeriesPoint{x:1.,y:100.};n];
        let err=lower_chart(ChartMark::Bar,0,"revenue",&bad,NumFmt::Usd,w,150.).unwrap_err();
        println!("\tif not sh_bad_chart(raw: pts.as_slice().take({}), w: {w:?}, want: {}): return false",n*2,literal(err.as_bytes()));
    }
    let err=lower_chart(ChartMark::Bar,0,"revenue",&[SeriesPoint{x:1.,y:f64::NAN}],NumFmt::Usd,300.,150.).unwrap_err();
    println!("\tpts[1]=0x7ff8000000000000\n\treturn sh_bad_chart(raw: pts.as_slice().take(2),w: 300.0,want: {})",literal(err.as_bytes()));
    println!("pub fn test_sh_scrub() -> bool:\n\tvar xs: FixedArray[f32,5]=fixed_new()");
    let pts:Vec<_>=[-5.,1.,1.,4.,9.].into_iter().enumerate().map(|(i,x)|{
        println!("\txs[{i}]={x:?}");
        ChartHitTarget{x,y:0.0,series_idx:0,point_idx:i as _,raw_x:0.,raw_y:0.,label:String::new()}
    }).collect();
    for x in [-6.,-5.,-2.,0.,1.,1.1,2.5,3.,9.,10.,f32::INFINITY,f32::NAN] {
        let index=scrub_nearest(&pts,x).map_or(u32::MAX,|p|p.point_idx);
        println!("\tif sh_scrub(xs: xs.as_slice(),pointer: f32_from_bits({}))!={index}: return false",x.to_bits());
    }
    println!("\treturn sh_scrub(xs: xs.as_slice().take(0), pointer: 0.0)==0xffffffff");
}
