// Exercise the fixed prefix and the public error path with the same bytes.
#[path = "adapter/lib.rs"]
mod adapter;
mod k {
    include!(env!("PORT_ABI"));
}
use exact_game_core::{
    data::{DecodeError, LoadReport},
    *,
};
use exact_game_save_check as stock;
struct Plain;
impl Game for Plain {
    type Args = u32;
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &u32) {}
    fn tick(_: &mut World, _: &Input, _: &u32) {}
}
fn main() {
    let sim = Sim::new::<Plain>(
        5,
        0,
        Identity {
            logic: 41,
            content: 73,
        },
    )
    .unwrap();
    let save = sim.save();
    let hash = sim.hash();
    let mut x = 0x9e3779b9u32;
    let mut count = 0u32;
    let mut accepted = 0;
    for i in 0..1_000_000u32 {
        let mut bytes = [0u8; 40];
        for word in bytes.chunks_exact_mut(4) {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            word.copy_from_slice(&x.to_le_bytes());
        }
        bytes[..8].copy_from_slice(b"EXACT3GS");
        let v = match i % 10 {
            0 => x,
            1 => 2,
            2 => 6,
            _ => 3 + x % 3,
        };
        bytes[8..12].copy_from_slice(&v.to_le_bytes());
        if i % 7 == 0 {
            bytes[(x % 8) as usize] ^= 1;
        }
        let size = (i % 41) as usize;
        let raw = if i % 65537 == 0 {
            &save[..]
        } else {
            &bytes[..size]
        };
        let h = k::gc_saves_head(raw).unwrap();
        let value = match Sim::identity_of(raw) {
            Ok(id) => (0, id.logic, id.content, 0, 0),
            Err(LoadError::NotASave) => (1, 0, 0, 0, 0),
            Err(LoadError::Version { saved }) => (2, 0, 0, saved, 0),
            Err(LoadError::Decode(DecodeError::End { at })) => (3, 0, 0, 0, at),
            other => panic!("input {i} {raw:02x?}: {other:?}"),
        };
        assert_eq!(
            (
                h.code,
                h.logic,
                h.content,
                if h.code == 2 { h.version } else { 0 },
                h.at as usize
            ),
            value,
            "input {i} {raw:02x?}"
        );
        let report = LoadReport {
            records: vec![],
            fields: vec![],
        };
        let original = stock::check::<Plain>(
            &[stock::Fixture {
                save: raw,
                report: report.clone(),
                drive: |_| {},
                hash,
            }],
            None,
        );
        let port = adapter::check::<Plain>(
            &[adapter::Fixture {
                save: raw,
                report,
                drive: |_| {},
                hash,
            }],
            None,
        );
        assert_eq!(port, original, "input {i} {raw:02x?}");
        accepted += u32::from(h.code == 0);
        count += 1;
    }
    assert!(accepted > 0 && accepted < count);
    println!("{{\"identity_of\":{count},\"check\":{count}}}");
}
