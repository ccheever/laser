fn json_str(line:&str,key:&str)->Option<String>{
    let mut dst=vec![0;line.len()];
    let n=gn::gn_json_string(line.as_bytes(),key.as_bytes(),&mut dst).unwrap();
    dst.truncate(n.try_into().ok()?);
    String::from_utf8(dst).ok()
}

fn json_value(line:&str,key:&str,kind:u32)->Option<u64>{
    let mut bits=[0];
    gn::gn_json_value(line.as_bytes(),key.as_bytes(),kind,&mut bits).unwrap().then_some(bits[0])
}
fn json_bool(line:&str,key:&str)->Option<bool>{json_value(line,key,1).map(|x|x!=0)}
fn json_u64(line:&str,key:&str)->Option<u64>{json_value(line,key,2)}
fn json_f32(line:&str,key:&str)->Option<f32>{json_value(line,key,3).map(|x|f32::from_bits(u32::try_from(x).unwrap()))}
