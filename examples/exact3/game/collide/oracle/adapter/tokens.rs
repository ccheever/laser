use std::fmt::Write;
let value=|kind,fields:&[f32]|{
    let mut tokens=String::new();
    let mut ends=Vec::new();
    for x in fields {
        write!(tokens,"{x:?}").unwrap();
        ends.push(tokens.len() as u32);
    }
    let mut buf=vec![0;tokens.len()+160];
    let n=port_ffi::co_debug_value(kind,tokens.as_bytes(),&ends,&mut buf).unwrap();
    buf.truncate(n as usize);
    buf
};
let shape=|s:&Shape|match *s {
    Shape::Sphere{radius}=>value(0,&[radius]),
    Shape::Capsule{radius,half_height}=>value(1,&[radius,half_height]),
    Shape::Box{half:v}=>value(2,&[v.x,v.y,v.z]),
};
let vector=|v:Vec3|value(3,&[v.x,v.y,v.z]);
let (tag,a,b)=match self {
    Unplaced::Size(v)=>(1,shape(v),Vec::new()),
    Unplaced::Pose(v)=>{
        let (t,q,s)=(v.translation,v.rotation,v.scale);
        (2,value(4,&[t.x,t.y,t.z,q.x,q.y,q.z,q.w,s.x,s.y,s.z]),Vec::new())
    }
    Unplaced::Offset(v)=>(3,vector(*v),Vec::new()),
    Unplaced::Stretched{shape:s,scale}=>(4,shape(s),vector(*scale))
};
let mut dst=vec![0;a.len()+b.len()+160];
let n=port_ffi::co_unplaced(tag,&a,&b,&mut dst).unwrap();
f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())
