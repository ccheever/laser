use exact_game_web::Session;
fn main() {
    if let Some(path) = std::env::args_os().nth(1) {
        use exact_game_web::core::{data, InputEvent, InputKind, Player};
        let files = std::path::Path::new(&path);
        for (file, kind) in [
            ("press", InputKind::Pressed("right".into())),
            ("release", InputKind::Released("right".into())),
        ] {
            let bytes = data::encode(&InputEvent {
                at: exact_game_web::core::Tick(0),
                player: Player(0),
                kind,
            });
            std::fs::write(files.join(file), bytes).unwrap();
        }
    }
    let mut s = Session::new(1, 0);
    let mut seed = 0x71d32a9bu64;
    let times = [
        28.,
        -10.,
        12.,
        25.,
        80.,
        5.,
        20.,
        21.,
        22.,
        72.,
        105.,
        106.,
        107.,
        1.,
        2.,
        3.,
        0.,
        -0.,
        f64::MAX,
        f64::from_bits(0x7ff8_0000_0000_0000),
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    for (i, t) in times
        .into_iter()
        .chain((0..32).map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            f64::from_bits(seed)
        }))
        .enumerate()
    {
        s.stamp(10.);
        s.stamp(t);
        let got = s.take_stamp().unwrap_or(f64::NAN);
        assert!(s.take_stamp().is_none());
        println!("pub fn test_stamp_{i}() -> bool:");
        if got.is_nan() {
            println!("\tlet result=gw_stamp({})", t.to_bits());
            println!("\treturn (result&0x7fffffffffffffff)>0x7ff0000000000000");
        } else {
            println!("\treturn gw_stamp({})=={}", t.to_bits(), got.to_bits());
        }
    }
}
