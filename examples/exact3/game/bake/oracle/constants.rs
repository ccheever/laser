mod k {include!("native/port.rs");}
fn main(){
    let mut name=[0u8;8];
    println!("static TARGET_NAMES:[&str;4]=[");
    for id in 0..4{
        let n=k::gb_name(id,&mut name,0).unwrap();
        println!("{:?},",std::str::from_utf8(&name[..n as usize]).unwrap());
    }
    println!("];");
}
