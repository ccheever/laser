use exact_game_durable::valid_name;
#[repr(C)]
struct Name(*const u8, u32);
extern "C" {
    fn laser_gdur_valid_name(name: Name, result: *mut u32) -> u32;
}
fn check(name: &str) {
    let mut code = 99;
    assert_eq!(
        unsafe { laser_gdur_valid_name(Name(name.as_ptr(), name.len() as u32), &mut code) },
        0
    );
    assert_eq!(code, valid_name(name).is_err() as u32, "{name:?}");
}
fn main() {
    let mut count = 0;
    for row in std::fs::read_to_string("reference/game/durable/tests/names.txt")
        .unwrap()
        .lines()
    {
        check(&row.split_once('\t').unwrap().1.replace("\\n", "\n"));
        count += 1;
    }
    for n in [0, 1, 63, 64, 65] {
        check(&"x".repeat(n));
    }
    check("é");
    let mut seed = 0x51eed_u32;
    for i in 0..1024 {
        let mut s = String::new();
        for _ in 0..i % 70 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(((seed >> 25) as u8) as char);
        }
        check(&s);
    }
    println!("{} name comparisons", count + 1030);
}
