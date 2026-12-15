use exact_location as loc;
mod k {
    include!(env!("LOC_BINDINGS"));
}
fn main() {
    let mut state = 0x918541a7_u32;
    for i in 0..10000 {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let n = if i < 8 { i } else { state };
        assert_eq!(k::loc_policy(n).unwrap(), loc::WindowPolicy::from_u32(n).as_u32());
    }
    println!("10000 policy conversions matched");
}
