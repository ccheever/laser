mod prefix;
fn main(){
    for n in [0,1,2,10,30,31,100,150,180,210,300,360,600] {
        std::env::set_var("CAMERA_TICKS",n.to_string());
        println!("{n} {:016x}",prefix::digest_600());
    }
}
