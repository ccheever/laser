fn curve(e:&str)->Option<[f64;4]>{
    let mut buf=[0;32];
    let n=laser_forma::forma_export_curve(e.as_bytes(),&mut buf).unwrap();
    (n!=0).then(||std::array::from_fn(|i|f64::from_le_bytes(buf[i*8..i*8+8].try_into().unwrap())))
}
fn members(stack:&str)->Vec<String>{
    let b=crate::export::refs::receive(|dst|laser_forma::forma_export_members(stack.as_bytes(),dst).unwrap());
    let mut v=crate::View(&b);
    let mut out=vec![];
    while !v.0.is_empty(){out.push(v.text())}
    out
}
pub(crate) fn alike(a:&Json,b:&Json)->bool{
    use crate::export::refs::tape;
    laser_forma::forma_export_json_alike(&tape(a),&tape(b)).unwrap()
}
