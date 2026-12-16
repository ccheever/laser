use exact_game_core::Player;
use exact_game_native::Bindings;
pub const SIZE: [f32; 2] = [WIDTH, HEIGHT];

pub fn bindings() -> Bindings {
    let mut bindings = Bindings::new();
    let mut data = [0; 25];
    for i in 0.. {
        match gn::gn_wharf_key(i, true, &mut data).unwrap() {
            0 => return bindings,
            65535 => unreachable!(),
            tag => {
                let a = (tag & 255) as usize;
                let b = a + ((tag >> 8) & 255) as usize;
                let result = bindings.bind_action(
                    Player(u8::try_from(tag >> 16).unwrap()),
                    std::str::from_utf8(&data[..a]).unwrap(),
                    std::str::from_utf8(&data[a..b]).unwrap(),
                );
                if result.is_err() {
                    assert_eq!(gn::gn_wharf_key(i, false, &mut data).unwrap(), 65534);
                    result.expect(std::str::from_utf8(&data).unwrap());
                }
            }
        }
    }
    unreachable!()
}
