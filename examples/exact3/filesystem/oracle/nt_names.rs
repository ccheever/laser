// The generated ABI and stock name() are test inputs, never build
// dependencies of the shared K module or driver.
include!(env!("NT_ABI"));
mod stock {
    use std::io;
    include!(env!("NT_NAME"));
    pub fn classify(s: &str) -> u32 {
        match name(s) {
            Ok(_) => 0,
            Err(e) if e.to_string() == "filesystem name too long" => 2,
            Err(e) if e.to_string() == "not a relative filesystem name" => 1,
            Err(e) => panic!("{e}"),
        }
    }
}

fn main() {
    let mut count = 0;
    let mut check = |s: &str| {
        let wire: Vec<_> = s.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let k = ffi::fs_nt_validate(&wire).unwrap();
        let expected = s.split(['/', '\\']).map(stock::classify).find(|&n| n != 0).unwrap_or(0);
        assert_eq!(k, expected, "{s:?}");
        count += 1;
    };
    for base in ["con", "PrN", "aux", "NUL", "CLOCK$", "com", "LpT", "conin$", ""] {
        for suffix in ["", "0", "1", "9", "10", "¹", "²", "³", "⁴", "x"] {
            for tail in ["", ".", "..", ".txt", " ", "s", "/ok", "\\x"] {
                check(&format!("{base}{suffix}{tail}"));
            }
        }
    }
    for n in 252..=258 {
        check(&"a".repeat(n));
        check(&format!("sub/{}🦊", "x".repeat(n-2)));
    }
    let atoms = ["a","1","..","/", "\\","x.",":"," ","*","?","\0","\x1f","<",">","|","\"",
                 "LPT", "com", "NUL", "¹", "🚀", "é", "Ď", "9", "CLOCK$", "con", "._"];
    let mut seed = 0x4e54_1030u32;
    for _ in 0..1_000_000 {
        let mut s = String::new();
        for _ in 0..(1 + seed % 9) {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push_str(atoms[(seed as usize >> 12) % atoms.len()]);
        }
        check(&s);
    }
    println!("{count} NT paths matched pinned Rust");
}
