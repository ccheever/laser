// @ref LLP 0002.003#113-s1-the-crux — replay S1's 30000 native cases and compare every selected site
use crate::{
    inputs::Set,
    native::{Result, ARMS},
};
use lexer_common::Token;

#[repr(C, align(16))]
#[derive(Clone, PartialEq, Eq, Debug)]
struct Guard([u8; 48]);

fn letter(b: u8) -> bool {
    b.is_ascii_alphabetic()
}

fn spec(src: &[u8], n: usize, mut p: usize, line: u32, ls: usize, out: &mut Guard) -> Result {
    while p < n && matches!(src[p], b' ' | b'\t') {
        p += 1;
    }
    let wrote = letter(src[p]) || src[p] == b'_';
    if wrote {
        let start = p;
        while p < n
            && (letter(src[p])
                || src[p].is_ascii_digit()
                || src[p] == b'_'
                || (src[p] == b'-' && letter(src[p + 1])))
        {
            p += 1;
        }
        let token = Token {
            start: start as u32,
            end: p as u32,
            line,
            col_kind: (((start - ls + 1) as u32) << 8) | 1,
        };
        unsafe {
            out.0.as_mut_ptr().add(16).cast::<Token>().write(token);
        }
    }
    Result {
        cursor: p,
        flag: u64::from(wrote),
    }
}

pub fn sites(sets: &[Set]) -> usize {
    let mut count = 0;
    for set in sets {
        let before = set.src.clone();
        for (i, site) in set.sites.iter().enumerate() {
            let initial = Guard([0xa5; 48]);
            let mut expected = initial.clone();
            let want = spec(
                &set.src,
                set.len,
                site.p,
                site.line,
                site.line_start,
                &mut expected,
            );
            assert_eq!(
                want,
                Result {
                    cursor: site.token.end as usize,
                    flag: 1
                }
            );
            let token = unsafe { expected.0.as_ptr().add(16).cast::<Token>().read() };
            assert_eq!(token, site.token, "reference span {} site {i}", set.name);
            for (name, step) in ARMS {
                let mut out = initial.clone();
                let got = unsafe {
                    step(
                        set.src.as_ptr(),
                        site.p,
                        out.0.as_mut_ptr().add(16).cast(),
                        site.line,
                        site.line_start,
                    )
                };
                assert_eq!(got, want, "{name} {} site {i}", set.name);
                assert_eq!(out, expected, "{name} {} site {i}: record/guards", set.name);
            }
            count += 1;
        }
        assert_eq!(set.src, before, "{} source and padding modified", set.name);
        eprintln!("PASS {}: {} sites, {} identifier bytes; all three arms + scalar spec + reference spans", set.name, set.sites.len(), set.ident_bytes);
    }
    count
}

struct Random(u64);
impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as u32
    }
}

pub fn s1() {
    let mut rng = Random(0x51cafe);
    let alphabet = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_0123456789- \t\n!";
    for c in 0..30_000 {
        let mut n = 1 + rng.next() as usize % 2048;
        if c < 256 {
            n = 32;
        }
        let mut src = vec![b'\n'; n + 64];
        for b in &mut src[..n] {
            *b = if c < 256 {
                c as u8
            } else {
                match c % 4 {
                    0 => rng.next() as u8,
                    1 => b' ',
                    2 => b'a',
                    _ => alphabet[rng.next() as usize % alphabet.len()],
                }
            };
        }
        if c % 7 == 0 && n > 32 {
            src[15] = b'-';
            src[16] = b'b';
            src[31] = b'-';
            src[32] = b'!';
        }
        let p = if c < 256 { 0 } else { rng.next() as usize % n };
        let ls = rng.next() as usize % (p + 1);
        let line = rng.next();
        let mut initial = Guard([0; 48]);
        for b in &mut initial.0 {
            *b = rng.next() as u8;
        }
        let before = src.clone();
        let mut expected = initial.clone();
        let want = spec(&src, n, p, line, ls, &mut expected);
        for (name, step) in ARMS {
            let mut out = initial.clone();
            let got = unsafe { step(src.as_ptr(), p, out.0.as_mut_ptr().add(16).cast(), line, ls) };
            assert_eq!(got, want, "{name} S1 case {c}");
            assert_eq!(out, expected, "{name} S1 case {c}: record/guards");
            assert_eq!(src, before, "{name} S1 case {c}: source/padding");
        }
    }
    eprintln!(
        "PASS S1: 30000 cases per arm; cursor, flag, record, output guards, source and padding"
    );
}
