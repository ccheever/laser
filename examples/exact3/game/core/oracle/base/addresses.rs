#[cfg(with_k)]
use super::k;
use super::Garden;
use exact_game_core::{Entity, Identity, RollKey, Sim, Tick, CHANCE_ID};
use std::io::Write;

struct Words(u64, u64);
impl RollKey for Words {
    fn words(&self) -> [u64; 2] {
        [self.0, self.1]
    }
}

pub fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    for x in bytes {
        write!(s, "{x:02x}").unwrap();
    }
    s
}

pub fn addresses(out: &mut impl Write) {
    #[cfg(with_k)]
    assert_eq!(k::gc_chance_id().unwrap(), CHANCE_ID);
    writeln!(out, "i {CHANCE_ID}").unwrap();
    let mut state = 0x7d36_f439_1f2c_cd50;
    let texts = [
        "",
        "growth",
        "aim",
        "dodge",
        "a\0b",
        "你好🐈",
        "é",
        "e\u{301}",
    ];
    let edge = [0, 1, u32::MAX as u64, 1 << 32, 1 << 63, u64::MAX];
    for seed in edge.into_iter().chain([next(&mut state), next(&mut state)]) {
        let mut sim = Sim::new::<Garden>((), seed, Identity::default()).unwrap();
        sim.edit(|w| {
            for j in 0..2048 {
                let selector = j % 4;
                let kind = next(&mut state);
                let mut value = next(&mut state);
                let mut tick = next(&mut state);
                let mut index = next(&mut state) as u32;
                if j < 144 {
                    value = edge[(j / 4) % 6];
                    tick = edge[j / 24];
                    index = edge[(j / 4 + j / 24) % 6] as u32;
                }
                let generated = format!("🍐{:016x}", next(&mut state));
                let name = if j & 4 == 0 {
                    texts[kind as usize % 8]
                } else {
                    &generated
                };
                let purpose = texts[next(&mut state) as usize % 8];
                let key = match selector {
                    0 => Words(kind, value).words(),
                    1 => Entity {
                        index: value as u32,
                        generation: (value >> 32) as u32,
                    }
                    .words(),
                    2 => value.words(),
                    _ => name.words(),
                };
                let draw = w.roll_n_at(Tick(tick), Words(key[0], key[1]), purpose, index);
                #[cfg(with_k)]
                {
                    let result = k::gc_draw(
                        seed,
                        tick,
                        index,
                        selector as u32,
                        kind,
                        value,
                        name.as_bytes(),
                        purpose.as_bytes(),
                    )
                    .unwrap();
                    assert_eq!(
                        (result.kind, result.value, result.draw, result.status),
                        (key[0], key[1], draw, 0)
                    );
                }
                writeln!(
                    out,
                    "a {seed} {tick} {index} {selector} {kind} {value} {} {} {} {} {draw}",
                    hex(name.as_bytes()),
                    hex(purpose.as_bytes()),
                    key[0],
                    key[1]
                )
                .unwrap();
            }
        });
    }
    #[cfg(with_k)]
    {
        for j in 0..=65535_u32 {
            let pair = (j as u16).to_be_bytes();
            let bytes = &pair[..];
            let valid = std::str::from_utf8(bytes).is_ok();
            assert_eq!(
                k::gc_draw(0, 0, 0, 3, 0, 0, bytes, b"").unwrap().status,
                if valid { 0 } else { 2 }
            );
            assert_eq!(
                k::gc_draw(0, 0, 0, 3, 0, 0, b"", bytes).unwrap().status,
                if valid { 0 } else { 1 }
            );
        }
        eprintln!("checked 131072 two-byte name and purpose admissions natively");
    }
}
