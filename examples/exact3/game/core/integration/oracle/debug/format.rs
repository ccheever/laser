use data::{DecodeError, Reader, Shape, Writer};
use exact_game_core::{self as stock, data};
include!("adapter.rs");

fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed = 0x5ca1ab1e_u64;
    for index in 0..n {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let word = [0, 9, 10, 15, 16, 255, u64::MAX]
            .get(index)
            .copied()
            .unwrap_or(seed);
        macro_rules! cases {
            ($ty:ident,$v:expr,$player:expr) => {{
                let x = $ty($v);
                let y = stock::$ty($v);
                macro_rules! compare {
                    ($fmt:literal,$flags:expr,$width:expr,$align:expr,$fill:expr) => {{
                        let actual = format!($fmt, x);
                        let expected = format!($fmt, y);
                        assert_eq!(actual, expected, "{} {}", stringify!($ty), word);
                        if index < 7 {
                            print!(
                                "{} {} {} {} {} {} ",
                                y.0, $player, $flags, $width, $align, $fill
                            );
                            for b in expected.as_bytes() {
                                print!("{b:02x}");
                            }
                            println!();
                        }
                    }};
                }
                compare!("{:?}", 0, 0, 0, "20");
                compare!("{:#?}", 4, 0, 0, "20");
                compare!("{:x?}", 16, 0, 0, "20");
                compare!("{:X?}", 32, 0, 0, "20");
                compare!("{:+#012x?}", 29, 12, 0, "20");
                compare!("{:界^10?}", 0, 10, 2, "e7958c");
                compare!("{:*>20?}", 0, 20, 0, "2a");
                compare!("{:_<21?}", 0, 21, 1, "5f");
                compare!("{:🟠^+#41X?}", 37, 41, 2, "f09f9fa0");
                compare!("{:+03?}", 9, 3, 0, "20");
                compare!("{:0<05?}", 8, 5, 1, "30");
                compare!("{:.3?}", 0, 0, 0, "20");
            }};
        }
        cases!(Tick, word, false);
        cases!(Player, word as u8, true);
        if index == 0 {
            let width = 65535;
            assert_eq!(
                format!("{:🟠^width$?}", Tick(word)),
                format!("{:🟠^width$?}", stock::Tick(word))
            );
        }
    }
    println!("iterations {n}");
}
