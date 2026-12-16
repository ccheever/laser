include!("origin.rs");
fn main(){
    let mut dst=[0;128];
    let n=ses_origin_message(24,b"",b"",b"",b"",b"",b"",&mut dst).unwrap();
    print!("{:?}",std::str::from_utf8(&dst[..n as usize]).unwrap());
}
