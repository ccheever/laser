let c=column(&crate::Collider::new(*shape).at(offset));
let mut descriptor=[0;10];
assert!(port_ffi::co_collider_payload(&[c],0,&mut descriptor).unwrap());
let (t,q,s)=(pose.translation,pose.rotation,pose.scale);
let mut a=[0;17];
a[..7].copy_from_slice(&descriptor[..7]);
a[7..].copy_from_slice(&[t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z].map(f32::to_bits));
let mut row=[0;17];
match port_ffi::co_place(&a,seeds,&mut row).unwrap(){
    0=>{},1=>return Err(Unplaced::Size(*shape)),2=>return Err(Unplaced::Pose(*pose)),
    3=>return Err(Unplaced::Offset(offset)),4=>return Err(Unplaced::Stretched{shape:*shape,scale:s}),
    _=>unreachable!()
}
let v=row.map(f64::from_bits);
let get=|i:usize|W::new(v[i],v[i+1],v[i+2]);
let core=match row[0]{
    0=>Core::Point(get(2)),1=>Core::Segment(get(2),get(5)),
    2=>Core::Box{c:get(2),axes:[get(5),get(8),get(11)],half:get(14)},_=>unreachable!()
};
Ok(Placed::of(core,v[1],seeds))
