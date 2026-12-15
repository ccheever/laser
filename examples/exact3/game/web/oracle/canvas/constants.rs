// Only Rust const items use build-time answers.
include!(env!("WEB_ABI"));
fn main() {
    let mut dst = [0; 5];
    let n = ffi::gw_reload_code(&mut dst).unwrap();
    std::fs::write(
        "reload_code.rs",
        format!("{:?}", std::str::from_utf8(&dst[..n as usize]).unwrap()),
    )
    .unwrap();
    fn label(slot: u32) -> String {
        let mut b = [0; 32];
        let n = ffi::gw_label(slot, &mut b).unwrap();
        String::from_utf8(b[..n as usize].to_vec()).unwrap()
    }
    println!("pub const SEED:u64={};", ffi::gw_canvas(0).unwrap());
    println!(
        "pub const ACTIONS:&[&str]=&[{:?},{:?}];",
        label(0),
        label(1)
    );
    println!(
        "pub const SPRITE:Publication<Sprite>=Publication::named({:?});",
        label(2)
    );
    println!("pub const SPRITE_NAME:&str={:?};", label(2));
}
