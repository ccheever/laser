#[allow(dead_code, unused_imports)]
mod k {
    include!("abi/gm_resources.rs");
}
mod rust {
    use std::hash::Hasher;
    include!("original.rs");
    trait MTLDevice {}
    trait MTLBuffer {}
    struct ProtocolObject<T: ?Sized>(std::marker::PhantomData<T>);
    struct Obj<T: ?Sized>(usize, usize, std::marker::PhantomData<T>);
    impl<T: ?Sized> Obj<T> {
        fn length(&self) -> usize {
            self.0
        }
    }
    fn buf(len: usize, slot: usize) -> Obj<dyn MTLBuffer> {
        Obj(len, slot, std::marker::PhantomData)
    }
    struct MetalCounters;
    impl MetalCounters {
        fn allocations(&mut self, _: usize) {}
    }
    mod ffi {
        use super::*;
        pub fn private_buffer(
            _: &ProtocolObject<dyn MTLDevice>,
            n: usize,
        ) -> Result<Obj<dyn MTLBuffer>, String> {
            Ok(buf(n, 3))
        }
    }
    #[derive(Clone, Copy)]
    enum IndexFormat {
        Uint16,
        Uint32,
    }
    struct IndirectClamp {
        free: Vec<Obj<dyn MTLBuffer>>,
    }
    struct Device {
        indirect: IndirectClamp,
        raw: ProtocolObject<dyn MTLDevice>,
        count: MetalCounters,
    }
    struct Transfers {
        indirect_cursor: usize,
        indirect_scratch: Vec<Obj<dyn MTLBuffer>>,
    }
    fn literal(s: &[u8]) -> String {
        let mut r = String::from("b\"");
        for b in s {
            r.push_str(&format!("\\x{b:02x}"))
        }
        r.push('"');
        r
    }
    pub fn run() {
        let mut seed = 0x8274991c5562a5u64;
        let mut rng = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        if std::env::args().len() > 1 {
            let mut tested = 0;
            for _ in 0..1_000_000 {
                let h = rng();
                let w = rng() as u32;
                let mut data = [0; 128];
                for c in data.chunks_exact_mut(8) {
                    c.copy_from_slice(&rng().to_le_bytes())
                }
                let bytes = &data[..rng() as usize % 129];
                let mut orig = FxHasher(h);
                orig.write(bytes);
                let got = super::k::gm_resources_bytes(h, bytes).unwrap();
                assert_eq!(got, orig.finish(), "{h} {bytes:?}");
                orig.write_u32(w);
                assert_eq!(
                    super::k::gm_resources_word(got, w).unwrap(),
                    orig.finish(),
                    "{got} {w}"
                );
                tested += 1;
            }
            println!("{{\"byte_sequences\":{tested},\"words\":{tested}}}");
            return;
        }
        for bytes in [b"".as_slice(), b"a", b"ab\0", b"\xff\x81ab", b"abcdefgh"] {
            for h in [0, 1, u64::MAX, rng()] {
                let mut orig = FxHasher(h);
                orig.write(bytes);
                println!(
                    "gm_resources_bytes(h: {h}, data: {})=={}",
                    literal(bytes),
                    orig.finish()
                );
                let w = rng() as u32;
                let x = orig.finish();
                orig.write_u32(w);
                println!("gm_resources_word(h: {x}, value: {w})=={}", orig.finish());
            }
        }
        batch::run();
        dispatch::run();
        lazy::run();
        stage::run();
        rows::run();
        print!("{}",std::fs::read_to_string("oracle/sdk.txt").unwrap());
        for row in std::fs::read_to_string("oracle/frames.tsv").unwrap().lines() {
            println!("{}", row.split_once('\t').unwrap().1);
        }
        let old = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        for bytes in [
            usize::MAX - 4096,
            usize::MAX - 4095,
            usize::MAX - 4094,
            usize::MAX,
        ] {
            let attempt = std::panic::catch_unwind(|| {
                IndirectClamp { free: vec![] }
                    .acquire(
                        &ProtocolObject(std::marker::PhantomData),
                        bytes,
                        &mut MetalCounters,
                    )
                    .unwrap()
                    .length()
            });
            let (status, needed) = match attempt {
                Ok(n) => (3, n),
                Err(_) => (5, 0),
            };
            println!("gm_test_round(bytes: {bytes}, code: {status}, needed: {needed})");
        }
        std::panic::set_hook(old);
        let mut device = Device {
            indirect: IndirectClamp { free: vec![] },
            raw: ProtocolObject(std::marker::PhantomData),
            count: MetalCounters,
        };
        for wide in [true, false] {
            for size in [
                0,
                1,
                2,
                3,
                4,
                5,
                0x1fffffffe,
                0x200000000,
                0x3fffffffc,
                0x400000000,
                u64::MAX,
            ] {
                let fmt = if wide {
                    IndexFormat::Uint32
                } else {
                    IndexFormat::Uint16
                };
                println!(
                    "gm_resources_limit(wide: {wide}, size: {size})=={}",
                    limit(&fmt, &size)
                );
            }
        }
        for (n, cursor, cap) in [
            (0, 0, 0),
            (1, 0, 0),
            (1, 0, 19),
            (1, 0, 20),
            (2, 8, 48),
            (2, 8, 49),
            (2, 8, 47),
            (1, 21, 20),
            (1, usize::MAX, usize::MAX),
            (usize::MAX / 20, 0, usize::MAX),
            (usize::MAX / 20 + 1, 0, 0),
        ] {
            let mut t = Transfers {
                indirect_cursor: cursor,
                indirect_scratch: vec![buf(cap, 0)],
            };
            let (a, bytes, base, next) = match reserve(&mut device, &mut t, n) {
                Ok(None) => (0, 0, 0, 0),
                Err(_) => (3, 0, 0, 0),
                Ok(Some((slot, at, count))) => (slot + 1, count * 20, at, t.indirect_cursor),
            };
            println!(
                "gm_test_reserve(n: {n}, cursor: {cursor}, cap: {cap}, a: {a}, bytes: {bytes}, base: {base}, next: {next})"
            );
        }
        for [x, y, z] in [
            [4096, 8192, 4096],
            [4096, 4096, 8192],
            [8192, 4096, 12288],
            [12288, 8192, 4096],
        ] {
            for count in 0..4 {
                for bytes in [0, 1, 4095, 4096, 4097, 8192, 8193, 12288, 12289] {
                    let pool = || IndirectClamp {
                        free: [x, y, z]
                            .into_iter()
                            .take(count)
                            .enumerate()
                            .map(|(i, len)| buf(len, i))
                            .collect(),
                    };
                    let mut p = pool();
                    p.recycle(vec![buf(bytes, 9)]);
                    let pos = p
                        .free
                        .iter()
                        .position(|b| b.1 == 9)
                        .map_or(4, |j| if j == count { 3 } else { j });
                    let mut q = pool();
                    let got = q.acquire(&device.raw, bytes, &mut device.count).unwrap();
                    let snapshot = |q: &IndirectClamp| {
                        let mut lengths = [0; 3];
                        for (l, b) in lengths.iter_mut().zip(&q.free) { *l = b.length(); }
                        [lengths[0],lengths[1],lengths[2],q.free.len()]
                    };
                    for (recycle, trial) in [(true,&mut p),(false,&mut q)] {
                        let [a,b,c,n]=snapshot(trial);
                        trial.clear();
                        let cleared=trial.free.len();
                        let slot=if recycle {pos} else {got.1};
                        println!("gm_test_loan(x: {x}, y: {y}, z: {z}, count: {count}, bytes: {bytes}, recycle: {recycle}, slot: {slot}, a: {a}, b: {b}, c: {c}, n: {n}, cleared: {cleared})");
                    }
                    let needed = IndirectClamp { free: vec![] }
                        .acquire(&device.raw, bytes, &mut device.count)
                        .unwrap()
                        .length();
                    println!(
                        "gm_test_pool(x: {x}, y: {y}, z: {z}, count: {count}, bytes: {bytes}, selected: {}, needed: {needed}, pos: {pos})",
                        got.1
                    );
                }
            }
        }
    }
}
fn main() {
    rust::run()
}
