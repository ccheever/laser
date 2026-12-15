fn pass_rows(rows:&[Row],rolls:&[Roll])->Vec<k::P2PassRow>{
    rows.iter().enumerate().map(|(i,r)| {
        let [na,nb]=r.normal.arm;
        let [ta,tb]=r.tangent.arm;
        let s=r.coeff.unwrap_or(SoftCoeffs{mass_scale:0.,impulse_scale:0.,bias_rate:0.});
        let roll=rolls.get(i).copied().unwrap_or_default();
        k::P2PassRow{
            a:r.ids[0].try_into().unwrap(), b:r.ids[1].try_into().unwrap(), count:r.count.try_into().unwrap(),
            joint:r.joint.is_some() as u32, swept:r.swept as u32, custom:r.coeff.is_some() as u32,
            nx:r.n.x,ny:r.n.y,nax:na.x,nay:na.y,nbx:nb.x,nby:nb.y,
            ndx:r.normal.diag.x,ndy:r.normal.diag.y,noff:r.normal.off,
            tax:ta.x,tay:ta.y,tbx:tb.x,tby:tb.y,tdx:r.tangent.diag.x,tdy:r.tangent.diag.y,toff:r.tangent.off,
            mu:r.mu,depth:r.depth,scale:s.mass_scale,decay:s.impulse_scale,bias:s.bias_rate,
            gx:r.gap.x,gy:r.gap.y,jx:r.j.x,jy:r.j.y,tx:r.t.x,ty:r.t.y,
            first:r.responded[0] as u32,second:r.responded[1] as u32,arm:roll.arm,spent:roll.spent
        }
    }).collect()
}
fn store_pass(rows:&mut [Row],rolls:&mut [Roll],impulses:&[u32]){
    let f=f32::from_bits;
    for (i,(r,j)) in rows.iter_mut().zip(impulses.chunks_exact(7)).enumerate(){
        r.j=V::new(f(j[0]),f(j[1]));
        r.t=V::new(f(j[2]),f(j[3]));
        r.responded=[j[4]!=0,j[5]!=0];
        if let Some(roll)=rolls.get_mut(i){roll.spent=f(j[6]);}
    }
}
// ABI transport for a whole scalar pass. K resolves the row order,
// updates the live bodies and owns the held impulses across iterations.
#[allow(clippy::too_many_arguments)]
fn scalar_pass(rows:&mut [Row], b:&mut [Body], sequence:&[usize], rolls:&mut [Roll],
               c:PhysicsConfig, h:f32, relax:bool, skip:usize, steps:u32, rolling:bool) -> u64 {
    let input=pass_rows(rows,rolls);
    let bodies=b.iter().map(|v| k::P2PassBody{vx:v.v.x,vy:v.v.y,spin:v.spin,
        mass:v.mass.inv_mass,inertia:v.mass.inv_inertia}).collect::<Vec<_>>();
    let order=sequence.iter().map(|&i|u32::try_from(i).unwrap()).collect::<Vec<_>>();
    let mut impulses=vec![0;rows.len()*7];
    let mut motion=vec![0;b.len()*3];
    let result=k::p2_pass(&input,&bodies,&order,&k::settings(c,h,relax),skip.try_into().unwrap(),steps,
        rolling,&mut impulses,&mut motion).unwrap();
    assert_eq!(result.status,0);
    let f=f32::from_bits;
    store_pass(rows,rolls,&impulses);
    for (v,x) in b.iter_mut().zip(motion.chunks_exact(3)) {
        v.v=V::new(f(x[0]),f(x[1]));
        v.spin=f(x[2]);
    }
    result.amount
}
