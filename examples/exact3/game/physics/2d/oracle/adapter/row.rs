fn pack(a:Axis)->k::P2Axis{
    k::P2Axis{a:k::v(a.arm[0]),b:k::v(a.arm[1]),diag:k::v(a.diag),off:a.off}
}
fn unpack(a:k::P2Axis)->Axis{
    Axis{arm:[k::unpack(a.a),k::unpack(a.b)],diag:k::unpack(a.diag),off:a.off}
}
fn input(r:&Row)->k::P2Row{
    let s=r.coeff.unwrap_or(SoftCoeffs{mass_scale:0.,impulse_scale:0.,bias_rate:0.});
    k::P2Row{n:k::v(r.n),normal:pack(r.normal),tangent:pack(r.tangent),mu:r.mu,depth:r.depth,
        coeff:k::PcSoftCoeffs{mass_scale:s.mass_scale,impulse_scale:s.impulse_scale,bias_rate:s.bias_rate},
        gap:k::v(r.gap),two:false,joint:false,swept:r.swept}
}
fn impulses(r:&Row)->k::P2Impulses {
    k::P2Impulses{j:k::v(r.j),t:k::v(r.t),first:r.responded[0],second:r.responded[1]}
}
fn transition(r:&mut Row,b:&[Body],op:u32,c:k::P2Config,start:bool)->Option<([usize;2],k::P2Pair)> {
    let [[x0,x1],[y0,y1]]=r.anchors;
    let e=r.joint.map(EntityKey::from_entity).unwrap_or_default();
    let m=r.key;
    let key=k::P2RowKey{a:r.ids[0].try_into().unwrap(),b:r.ids[1].try_into().unwrap(),bucket:r.bucket as u32,
        low:m.low.index,lowgen:m.low.generation,high:m.high.index,highgen:m.high.generation,
        part0:m.low_subshape,part1:m.high_subshape,joint:r.joint.is_some() as u32,entity:e.index,generation:e.generation};
    let state=k::P2Constraint {key,locator:r.locator as u64,
        row:input(r),custom:r.coeff.is_some(),contacts:r.count.try_into().unwrap(),
        x0:k::v(x0),x1:k::v(x1),y0:k::v(y0),y1:k::v(y1),
        radii:k::v(vec2(r.disc_radius)),restitution:r.restitution,rest:r.rest,
        impulses:impulses(r),geom:k::v(r.geometric_gap),touching:r.touching,
        close0:r.closing_gap[0],close1:r.closing_gap[1],rate:k::v(vec2(r.approach))
    };
    let targets=k::p2_targets(op,&state,c.relax).unwrap();
    if !targets.active {return None;}
    let ids=[targets.low as usize,targets.high as usize];
    let [a,z]=ids.map(|i| {
        let v=&b[i];
        k::P2Cell{x:v.p.x,y:v.p.y,c:v.rot.x,s:v.rot.y,vx:v.v.x,vy:v.v.y,
            spin:v.spin,mass:v.mass.inv_mass,inertia:v.mass.inv_inertia}
    });
    let updated=k::p2_window(op,&state,&c,start,&a,&z,k::IEEE_ZERO).unwrap();
    let s=updated.state;
    r.n=k::unpack(s.row.n);
    r.normal=unpack(s.row.normal);
    r.tangent=unpack(s.row.tangent);
    r.gap=k::unpack(s.row.gap);
    r.geometric_gap=k::unpack(s.geom);
    r.j=k::unpack(s.impulses.j);
    r.t=k::unpack(s.impulses.t);
    r.responded=[s.impulses.first,s.impulses.second];
    r.touching=s.touching;
    r.closing_gap=[s.close0,s.close1];
    r.approach=[s.rate.x,s.rate.y];
    Some((ids,updated.pair))
}
