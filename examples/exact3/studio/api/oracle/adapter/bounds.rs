include!(concat!(env!("K_ABI"),"/studio.rs"));
fn main() {
    println!("impl Bounds {{ pub const DECLARED: Self=Self{{live:{},refreshes:{}}}; }}",ffi::st_declared(true).unwrap(),ffi::st_declared(false).unwrap());
}
