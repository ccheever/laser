let (tag,dim)=match *shape {
    Shape::Sphere{radius}=>(0,[radius,0.,0.]),
    Shape::Capsule{radius,half_height}=>(1,[radius,half_height,0.]),
    Shape::Box{half}=>(2,[half.x,half.y,half.z])
};
let (t,q,s)=(pose.translation,pose.rotation,pose.scale);
let mut a=[0;17];
a[0]=tag;
a[1..].copy_from_slice(&[dim[0],dim[1],dim[2],offset.x,offset.y,offset.z,t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z].map(f32::to_bits));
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
