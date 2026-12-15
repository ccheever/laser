use crate::{k, random};
pub fn run(save: bool) {
    let fixed = [
        "", "000000", "0123FF", "aBcD1234", "0g0000", "ff000", "vvvvvv", "éff00", "+F+0+1",
        "11223344", "😀ff", "00ff0!",
    ];
    let mut seed = 358628;
    let n = if save {
        fixed.len() * 8 + 96
    } else {
        1_000_000
    };
    for i in 0..n {
        let s = if i < fixed.len() * 8 {
            fixed[i / 8].to_string()
        } else {
            let len = [6, 6, 8, 8, 5, 7, 9, 6][random(&mut seed) % 8];
            (0..len)
                .map(|_| b"0123456789abcdefABCDEF+G"[random(&mut seed) % 24] as char)
                .collect()
        };
        let width = 3 + (i % 2) as u32;
        let leaf = i & 2 != 0;
        let forced = i & 4 != 0;
        let (want, expected) = crate::color_reference(&s, width, leaf, forced);
        let mut buf = [0; 4];
        let got = k::st_color(s.as_bytes(), width, leaf, forced, &mut buf).unwrap();
        assert_eq!(got, want, "{s:?} {i}");
        if want > 0 {
            assert_eq!(&buf[..want as usize], expected);
        }
        if save {
            let mut data = vec![(i % 8) as u8, u8::try_from(s.len()).unwrap(), (want + 4) as u8];
            data.extend(s.bytes());
            data.extend(expected);
            for b in data {
                print!("{b:02x}")
            }
            println!()
        }
    }
    if !save {
        println!("{n}")
    }
}
