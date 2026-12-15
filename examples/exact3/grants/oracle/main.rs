include!(concat!(env!("LANE_ROOT"), "/scratch/native/grants.rs"));
use exact_grants as reference;
fn main() {
    let mut seed = 0x36451u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let alphabet = b"aBd9---._!?";
    for i in 0..4096 {
        let mut s = String::from("_");
        for _ in 0..(i%19) {
            s.push(alphabet[next() as usize % alphabet.len()] as char);
        }
        s.push_str(["._tcp","._udp","._TCP",""][i%4]);
        assert_eq!(ffi::gr_is_service_type(s.as_bytes()).unwrap(), reference::is_service_type(&s), "{s}");
    }
    println!("4096 service types matched");
}
