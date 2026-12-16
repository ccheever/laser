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
    // At the exact cutoff the first wedge disappears. A negative
    // third value must not shrink the denominator of the other wedges.
    let threshold=1e-5/std::f64::consts::TAU;
    assert_eq!(threshold*std::f64::consts::TAU,1e-5);
    println!("pub fn test_sh_chart_extents() -> bool:\n\tvar pts: FixedArray[u64,6]=fixed_new()");
    for (mark,width,ys) in [
        (ChartMark::Pie,300.,&[threshold,1.-threshold,-0.5][..]),
        (ChartMark::Pie,300.,&[f64::from_bits(threshold.to_bits()+1),1.-threshold,0.]),
        (ChartMark::Bar,22.,&[1.]),
    ] {
        let raw:Vec<_>=ys.iter().enumerate().map(|(i,&y)|SeriesPoint{x:i as f64,y}).collect();
        for (i,p) in raw.iter().enumerate() {
            println!("\tpts[{}]={}\n\tpts[{}]={}",2*i,p.x.to_bits(),2*i+1,p.y.to_bits());
        }
        let c=lower_chart(mark,0,"revenue",&raw,NumFmt::Usd,width,150.).unwrap();
        println!("\tif not sh_chart_width(w: {width:?},mark: {},raw: pts.as_slice().take({}),wire: {},hits: {},flags: {},base: {}): return false",
            mark as u8,raw.len()*2,literal(&c.wire),literal(c.hit_targets_wire.as_bytes()),c.flags,literal(c.wire_b64.as_bytes()));
    }
    println!("\treturn true");
    let overflow=[SeriesPoint{x:-f64::MAX,y:1.},SeriesPoint{x:f64::MAX,y:2.}];
    let err=lower_chart(ChartMark::Scatter,0,"revenue",&overflow,NumFmt::Usd,300.,150.).unwrap_err();
    println!("pub fn test_sh_scatter_overflow() -> bool:\n\tvar raw: FixedArray[u64,4]=fixed_new()");
    for (i,p) in overflow.iter().enumerate() {
        println!("\traw[{}]={}\n\traw[{}]={}",2*i,p.x.to_bits(),2*i+1,p.y.to_bits());
    }
    println!("\treturn sh_bad_chart_mark(mark: 3,raw: raw.as_slice(),w: 300.0,want: {})",literal(err.as_bytes()));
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

// Record the four public binary32 fields separately from the common wire
// vectors. Rust's finite f64 min/max ties depend on the target.
fn domains() {
    use exact_sdui_wire::{NumFmt, SeriesPoint};
    let arm = cfg!(target_arch="aarch64");
    assert!(arm || cfg!(target_arch="x86_64"));
    let arch = std::env::consts::ARCH;
    for (id, tag, coords) in [
        (1,0,&[(-0.,1.),(0.,2.)][..]),
        (2,0,&[(0.,1.),(-0.,2.)]),
        (3,1,&[(1.,-0.)]),
        (4,2,&[(-0.,-0.)]),
        (5,2,&[(1.,0.),(2.,-0.)]),
        (6,3,&[(0.,0.),(-0.,-0.)]),
        (7,5,&[(-0.,5.),(0.,5.)]),
        (12,4,&[(1.,0.),(2.,-0.)]),
    ] {
        let points:Vec<_>=coords.iter().map(|&(x,y)| SeriesPoint{x,y}).collect();
        let c=lower_chart(ChartMark::from_u8(tag).unwrap(),0,"revenue",&points,NumFmt::Usd,300.,150.).unwrap();
        println!("pub fn test_sh_zero_a{id}_{arch}() -> bool:\n\tvar raw: FixedArray[u64,4]=fixed_new()");
        for (i,p) in points.iter().enumerate() {
            println!("\traw[{}]={}\n\traw[{}]={}",2*i,p.x.to_bits(),2*i+1,p.y.to_bits());
        }
        println!("\treturn sh_zero_domain(arm: {arm},mark: {tag},raw: raw.as_slice().take({}),xmin: {:#010x},xmax: {:#010x},ymin: {:#010x},ymax: {:#010x})",
            points.len()*2,c.x_min.to_bits(),c.x_max.to_bits(),c.y_min.to_bits(),c.y_max.to_bits());
    }
}
