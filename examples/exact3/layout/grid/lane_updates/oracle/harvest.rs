fn emit(op: i64, a: &[i64], b: &[i64]) {
    use std::fmt::Write;
    let mut line=format!("{}\t",op);
    for x in [op,a.len() as i64,b.len() as i64].iter().chain(a).chain(b) {
        for byte in x.to_le_bytes(){write!(line,"{byte:02x}").unwrap();}
    }
    println!("{line}");
}
fn final_row(axis:usize,grid:LayoutUnit,basis:Option<LayoutUnit>,limits:[LayoutUnit;2],
    edges:[LayoutUnit;2],contained:bool,ov:LayoutRect,definite:bool,proved:bool,save:bool,obs:bool,
    running:&[i64],size:LayoutSize,rect:LayoutRect,proof:HeightProof) {
    let mut a=vec![axis as i64,grid.raw() as i64,basis.is_some() as i64,basis.unwrap_or_default().raw() as i64,
        limits[0].raw() as i64,limits[1].raw() as i64,edges[0].raw() as i64,edges[1].raw() as i64,
        contained as i64,ov.x.raw() as i64,ov.y.raw() as i64,ov.width.raw() as i64,ov.height.raw() as i64,
        definite as i64,proved as i64,save as i64,obs as i64];
    a.extend_from_slice(running);
    emit(1,&a,&[size.width.raw() as i64,size.height.raw() as i64,rect.x.raw() as i64,rect.y.raw() as i64,
        rect.width.raw() as i64,rect.height.raw() as i64,proof as i64,(save&&axis==0) as i64,(save&&axis==0&&obs) as i64]);
}
pub(crate) fn extra(){
    // Supply only the fields read by the original finish calculation.
    struct Geom {limits:[[LayoutUnit;2];2],basis:[Option<LayoutUnit>;2],edges:[LayoutUnit;2],definite_block:bool}
    struct Params {grid_axis:usize,grid_inner:LayoutUnit,geom:Geom}
    let mut seed=173u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); seed};
    let u=LayoutUnit::from_raw;
    for n in 0..128 {
        let p=Params{grid_axis:n%2,grid_inner:u((next()>>1) as i32),geom:Geom{
            limits:[[u(40),u(1_000)];2],basis:[(n&2!=0).then_some(u(777));2],
            edges:[u(9),u(21)],definite_block:n&4!=0}};
        let running_pos=vec![match n%5 {0=>i64::from(i32::MIN)-1,1=>i64::from(i32::MAX)+1,_=>i64::from(next()%1300)},n as i64-120];
        let overflow_accum=LayoutRect{x:u(-22),y:u(-32),width:u((next()>>1) as i32),height:u(4029)};
        let overflow_contained=n&8!=0;
        let proved=n&16!=0;
        let save_record=n&32==0;
        let recording=n&64==0;
        // STOCK_FINISH
        final_row(p.grid_axis,p.grid_inner,p.geom.basis[stack_axis],p.geom.limits[stack_axis],
            p.geom.edges,overflow_contained,overflow_accum,p.geom.definite_block,proved,save_record,
            recording,&running_pos,total_size,final_overflow,proof);
    }
}
