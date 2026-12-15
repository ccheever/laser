// Compare the public parsers and the private DLL parser separately.
include!("dll_reference.rs");
#[path = "file_cases.rs"]
mod files;
use super::*;
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn at(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
}
fn outcome(r: Result<()>) -> Option<(&'static str, String, Option<String>)> {
    r.err().map(|e| (e.code, e.reason, e.remedy))
}
pub fn run() {
    let mut bank: [Vec<Vec<u8>>; 10] = Default::default();
    fixtures::cases(|k, _, b| bank[k as usize].push(b.to_vec()));
    const SEED: u64 = 0x7463616765343031;
    let mut rng = Rng(SEED);
    let paths = [
        "",
        "bin/exact",
        "x\0\n",
        "न/é/✓",
        "\"'\\",
        "../.app",
        "\u{1b}\r\t",
        "Ω.rs",
    ];
    let mut image = Vec::new();
    for kind in [0u32, 1, 2, 3, 5, 6, 7, 8, 9, 4] {
        let pool = &bank[kind as usize];
        let mut pass = 0usize;
        let mut fail = 0usize;
        for i in 0..1_000_000usize {
            image.clear();
            image.extend_from_slice(&pool[rng.at(pool.len())]);
            let path = paths[rng.at(paths.len())];
            let len = image.len();
            let at = rng.at(len + 1);
            match i % 16 {
                0 => image.truncate(at),
                1 => image.resize(rng.at(2 * len + 33), i as u8),
                2 | 3 => {
                    let other = &pool[rng.at(pool.len())];
                    let from = rng.at(other.len() + 1);
                    image.truncate(at);
                    image.extend_from_slice(&other[from..])
                }
                4 => image.extend_from_slice(&rng.next().to_le_bytes()),
                5 | 6 | 7 if len != 0 => {
                    let a = rng.at(len);
                    let n = (1 << rng.at(4)).min(len - a);
                    let v = [
                        0,
                        u64::MAX,
                        1,
                        (len as u64).saturating_sub(1),
                        len as u64,
                        len as u64 + 1,
                        0x80000000,
                        rng.next(),
                    ][rng.at(8)];
                    image[a..a + n].copy_from_slice(&v.to_le_bytes()[..n]);
                }
                8 if len != 0 => image[0] = (i / 16) as u8,
                9 if len != 0 => {
                    let fields: &[usize] = match kind {
                        0 | 1 | 5 => &[
                            16, 18, 20, 32, 54, 56, 64, 72, 80, 96, 104, 112, 120, 128, 152, 176,
                            184, 192, 208, 224, 240, 256,
                        ],
                        3 | 4 => &[
                            0, 60, 128, 132, 134, 148, 150, 152, 168, 260, 272, 276, 280, 284, 300,
                        ],
                        7 => &[0, 8, 10, 11, 56, 57, 65, 66, 67, 68, 72, 84, 100],
                        _ => &[0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52],
                    };
                    image[fields[rng.at(fields.len())] % len] = (i / 16) as u8
                }
                10 if len != 0 => {
                    let a = rng.at(len);
                    let b = a + rng.at(len - a + 1);
                    image[a..b].fill([0, 0xff, b' ', b'\n', b'\t', 0x80, b'/', b'9'][rng.at(8)]);
                }
                11..=14 if len != 0 => {
                    for _ in 0..1 + rng.at(6) {
                        image[rng.at(len)] = rng.next() as u8;
                    }
                }
                _ => {}
            }
            let a = outcome(if kind == 4 {
                verify_windows_image(&image, path, true)
            } else {
                reference(kind, path, &image)
            });
            let b = outcome(match kind {
                0..=3 => {
                    bridge::verify_host_executable(&image, Target::ALL[kind as usize].tag(), path)
                }
                4 => bridge::verify(4, path, &image),
                5 => bridge::verify_android_so(&image, path),
                6 | 7 => bridge::verify_ios_binary(&image, path, kind == 7),
                8 | 9 => bridge::verify_ios_unsigned_binary(&image, path, kind == 9),
                _ => unreachable!(),
            });
            if a != b {
                let hex = image.iter().map(|x| format!("{x:02x}")).collect::<String>();
                let diff = json!([SEED, kind, i, path, hex, a, b]);
                std::fs::write("first-payload-difference.json", diff.to_string()).unwrap();
                panic!("first generated difference {diff}");
            }
            if a.is_none() {
                pass += 1
            } else {
                fail += 1
            }
        }
        assert!(pass > 0 && fail > 0);
        println!(
            "{}",
            json!({"seed":SEED,"kind":kind,"ok":pass,"refused":fail})
        );
    }
    files::run();
}
