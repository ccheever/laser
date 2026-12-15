// Same seed and grammar in both consumers. Transfer the reference's
// answers through a pipe and compare each one before advancing.
use exact_js_intl_catalogue::{IntlCatalogue, PostcardBlobProvider};
use std::fmt::Write as _;
use std::io::{self, BufRead, Write};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn n(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(n).unwrap()).unwrap()
    }
    fn choose<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.n(items.len())]
    }
    fn word(&mut self, len: usize, alphabet: &[u8]) -> String {
        (0..len)
            .map(|_| char::from(*self.choose(alphabet)))
            .collect()
    }
    fn tag(&mut self, i: usize) -> String {
        let alpha = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
        let alnum = b"abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
        let mut t = if i % 11 == 0 {
            self.choose(&["", "a", "und", "abcd", "2r", "x", "en_US", "es", "root"])
                .to_string()
        } else {
            let n = 2 + self.n(2);
            self.word(n, alpha)
        };
        if self.n(2) == 0 {
            t.push('-');
            t.push_str(&self.word(4, alpha));
        }
        if self.n(2) == 0 {
            t.push('-');
            t.push_str(self.choose(&["419", "US", "Gb", "000", "fr", "jp"]));
        }
        for _ in 0..self.n(5) {
            t.push('-');
            if self.n(3) == 0 {
                t.push_str(self.choose(&["1996", "fonipa", "FONIPA", "valencia", "1901"]));
            } else {
                let n = 5 + self.n(4);
                t.push_str(&self.word(n, alnum));
            }
        }
        for _ in 0..self.n(5) {
            match self.n(7) {
                0 => t.push_str(self.choose(&[
                    "-t-fr-latn-FR-1996-1996",
                    "-t-de-AT",
                    "-T-EN-h0-hybrid",
                    "-t-m0-names",
                    "-t-m0",
                    "-t-en-1996-abcde",
                    "-t-en-1901-1996-1901",
                ])),
                1 => t.push_str(self.choose(&[
                    "-u-foo-bar-foo",
                    "-u-kf-upper-nu-latn",
                    "-U-Nu-TrUe-nu-arab",
                    "-u-ha-true-more",
                    "-u-1a-0b-abc",
                    "-u-aa",
                    "-u-aa-01",
                    "-u-12",
                    "-u-ca-gregory-hc-h23",
                ])),
                2 => {
                    let d = u8::try_from(self.n(10)).unwrap();
                    write!(t, "-{}-abc-{}-def", char::from(48 + d), char::from(112 + d)).unwrap();
                }
                3 => t.push_str(self.choose(&["-X-a-b", "-x-12345678", "-x", "-x-abc-1-abc"])),
                _ => {
                    t.push('-');
                    t.push(char::from(*self.choose(alnum)));
                    for _ in 0..1 + self.n(4) {
                        t.push('-');
                        let n = 2 + self.n(7);
                        t.push_str(&self.word(n, alnum));
                    }
                }
            }
        }
        match i % 9 {
            0 => {
                let k = self.n(t.len() + 1);
                t.insert_str(k, self.choose(&["\n", "\0", "-", "--", ".", "_", "é", " "]));
            }
            1 => t.push_str(self.choose(&[
                "-",
                "-a-",
                "-abcdefghi",
                "-123456789",
                "-!",
                "-.-_B /.",
                "-0",
                "-xyz",
                "-u-abcdefghi",
            ])),
            2 => {
                let k = self.n(t.len() + 1);
                t.truncate(k);
            }
            3 => {
                for _ in 0..self.n(4) {
                    t.push('-');
                    let n = self.n(10);
                    t.push_str(&self.word(n, alnum));
                }
            }
            _ => {}
        }
        t
    }

    fn wire(&mut self, i: usize) -> Vec<u8> {
        let mut b = b"EXICU02\0".to_vec();
        let mode = i % 16;
        let count = self.n(4);
        if mode == 0 {
            put(&mut b, self.next() | (1 << 40));
        } else {
            put(&mut b, count as u64);
        }
        for _ in 0..count {
            let n = self.n(13);
            put(&mut b, n as u64);
            for _ in 0..n {
                b.push(self.next().to_le_bytes()[0]);
            }
        }
        let markers = self.n(3) + 1;
        put(
            &mut b,
            if mode == 1 {
                self.next() | (1 << 32)
            } else {
                markers as u64
            },
        );
        for _ in 0..markers {
            b.extend_from_slice(&self.next().to_le_bytes()[..4]);
            let option = if mode == 2 {
                u8::try_from((i / 16) % 256).unwrap()
            } else {
                self.n(2) as u8
            };
            b.push(option);
            if option == 1 {
                put(&mut b, self.next());
            }
            b.push(if mode == 3 {
                u8::try_from((i / 16) % 256).unwrap()
            } else {
                self.n(2) as u8
            });
            let entries = self.n(4);
            put(
                &mut b,
                if mode == 4 {
                    self.next() | (1 << 32)
                } else {
                    entries as u64
                },
            );
            for _ in 0..entries {
                for _ in 0..2 {
                    let bytes = if mode == 5 {
                        *self.choose(&[
                            &b"\xc0\x80"[..],
                            b"\xff",
                            b"\xed\xa0\x80",
                            b"\xf4\x90\x80\x80",
                            b"A\x80",
                        ])
                    } else {
                        *self.choose(&[
                            &b""[..],
                            b"und",
                            b"en-US",
                            b"abc",
                            b"\r\n",
                            b"en\0",
                            b"a",
                            b"12345678",
                        ])
                    };
                    put(&mut b, bytes.len() as u64);
                    b.extend_from_slice(bytes);
                }
                put(
                    &mut b,
                    if mode == 6 {
                        self.next()
                    } else {
                        self.next() % 5
                    },
                );
            }
        }
        let k = 8 + self.n(b.len() - 8);
        match mode {
            7 => b.truncate(k),
            8 => b[k] = self.next().to_le_bytes()[0],
            9 => {
                b.splice(k..k, [0xff; 11]);
            }
            10 => b.truncate(self.n(10)),
            11 => {
                b.splice(8..9, [0x80, 0x80, 0x80, 0x80, 0x10]);
            }
            12 => b.extend_from_slice(&self.next().to_le_bytes()),
            _ => {}
        }
        b
    }
}
fn put(b: &mut Vec<u8>, mut n: u64) {
    while n >= 128 {
        b.push((n.to_le_bytes()[0] & 127) | 128);
        n >>= 7;
    }
    b.push(n.to_le_bytes()[0]);
}

fn main() {
    let compare = std::env::args().nth(1).as_deref() == Some("compare");
    let mut rng = Rng(0x7259_e1c3_19d6_f50a);
    let bytes = std::fs::read(std::env::var("INTL_ASSET").unwrap()).unwrap();
    let cat = IntlCatalogue::from_postcard(&bytes).unwrap();
    let mut input = io::BufReader::new(io::stdin().lock());
    let mut output = io::BufWriter::new(io::stdout().lock());
    let mut expected = String::new();
    // The two audit sizes double as a worst-order regression.
    for n in [500, 2000] {
        let mut tag = String::from("en");
        let mut sorted = tag.clone();
        for i in 0..n {
            write!(tag, "-v{:04}", n - i - 1).unwrap();
            write!(sorted, "-v{i:04}").unwrap();
        }
        let now = std::time::Instant::now();
        for _ in 0..20 {
            cat.validate_locale(std::hint::black_box(&tag)).unwrap();
        }
        eprintln!(
            "{} {n} descending variants per validation {:?}",
            if compare { "K" } else { "Rust" },
            now.elapsed() / 20
        );
        assert_eq!(keys(&tag), (sorted.clone(), sorted));
    }
    let minimal = std::fs::read(
        std::path::Path::new(&std::env::var("INTL_ASSET").unwrap()).with_file_name("minimal.bin"),
    )
    .unwrap();
    let mut opened = 0;
    let mut valid = 0;
    let mut accepted = 0;
    let mut tested = 0;
    for i in 0..1_000_000 {
        let t = rng.tag(i);
        let locale = cat.validate_locale(&t);
        let keys = if locale.is_ok() {
            valid += 1;
            Some(keys(&t))
        } else {
            None
        };
        let mut b = rng.wire(i);
        if i % 1000 == 999 {
            // Keep a valid provider and vary the trailing bytes (Postcard
            // stops at the end of the first complete frame).
            b.splice(..0, minimal.iter().copied());
        }
        let blob = PostcardBlobProvider::from_bytes(&b).map(|p| {
            accepted += 1;
            let mut rows = p.marker_byte_breakdown();
            assert!(rows.windows(2).all(|w| w[0].2 >= w[1].2));
            // Rust's HashMap does not prescribe the order of equal totals.
            rows.sort();
            (p.unique_payload_count(), p.marker_count(), rows)
        });
        let open = IntlCatalogue::from_postcard(&b).map(|c| c.cache_len());
        if open.is_ok() {
            opened += 1;
        }
        let answer = format!("{locale:?} {keys:?} {blob:?} {open:?}\n");
        if compare {
            expected.clear();
            input.read_line(&mut expected).unwrap();
            assert_eq!(expected, answer, "case {i}: tag={t:?} bytes={b:?}");
        } else {
            output.write_all(answer.as_bytes()).unwrap();
        }
        tested += 1;
    }
    if compare {
        assert!(input.fill_buf().unwrap().is_empty());
        println!("{tested} {valid} {accepted} {opened}");
    }
}
