// Standalone reference client, compiled once against each Cargo product.
// Retain every rejection cursor, receipt and message. Compare the whole
// output byte stream, including unquantized float bits in native renders.
mod stream;
use exact_game_audio::*;
use exact_game_core::{data::Hasher, Tick};
use std::io::Write;
fn hash(data: &[u8]) -> u64 {
    let mut h = Hasher::new();
    h.bytes(data);
    h.finish()
}
fn main() {
    view_probes();
    let mut raw =
        std::io::BufWriter::new(std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap());
    let mut receipt = Receipt::default();
    let mut seed = 0x6809u32;
    for (which, data) in [
        encode(&stream::batch()),
        stream::sounds().encode(),
        stream::heard_sounds().encode(),
    ]
    .into_iter()
    .enumerate()
    {
        let mut test = |index: usize, bytes: &[u8]| {
            let result = if which == 0 {
                decode(bytes)
                    .map(|b| encode(&b))
                    .map_err(|err| batch_refused(&err))
            } else {
                Audio::decode(bytes).map(|a| a.encode())
            };
            match result {
                Ok(b) => println!("{which} {index} {:016x} ok {:016x}", hash(bytes), hash(&b)),
                Err(e) => {
                    receipt.write(&e);
                    println!(
                        "{which} {index} {:016x} {} {} {:?}",
                        hash(bytes),
                        e.code(),
                        e,
                        receipt.bytes
                    );
                }
            }
        };
        for n in 0..data.len() {
            test(n, &data[..n]);
        }
        let mut changed = data.clone();
        for i in 0..2048 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let n = seed as usize % changed.len();
            changed[n] ^= 1 << (seed >> 29);
            test(data.len() + i, &changed);
            changed[n] = data[n];
        }
    }
    for a in [stream::sounds(), stream::heard_sounds()] {
        let mut m = Mixer::new(stream::RATE, &a);
        m.push(&stream::batch()).unwrap();
        let mut r = Rendered::default();
        m.render(Tick(0)..Tick(stream::TICKS), stream::HZ, &mut r)
            .unwrap();
        for x in r.samples {
            raw.write_all(&x.to_bits().to_le_bytes()).unwrap();
        }
    }
}
fn view_probes() {
    let mut m = Mixer::new(stream::RATE, &stream::sounds());
    let mut r = Rendered::default();
    m.push(&stream::batch()).unwrap();
    m.render(Tick(0)..Tick(1), stream::HZ, &mut r).unwrap();
    let snapshot = |v: &Rendered| {
        (
            v.digest(),
            v.samples.len(),
            v.master().len(),
            v.sounds.len(),
            v.dropped.len(),
            v.late.len(),
        )
    };
    let before = snapshot(&r);
    assert!(before.1 > 0 && before.2 > 0);
    m.make_room(8, 2, 100, &mut r);
    assert_eq!(snapshot(&r), before);
    let missing = BusId::named("unregistered");
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let error = std::panic::catch_unwind(|| r.bus(missing)).unwrap_err();
    std::panic::set_hook(old);
    let msg = error
        .downcast_ref::<String>()
        .map(|s| s.as_str())
        .or_else(|| error.downcast_ref::<&str>().copied());
    assert_eq!(msg, Some("the bus is registered with `Audio::bus`"));
    for mat in [
        MaterialProfile::Terracotta,
        MaterialProfile::Wood,
        MaterialProfile::Stone,
        MaterialProfile::Glass,
        MaterialProfile::Metal,
    ] {
        assert!(!mat.modes().is_empty());
    }
}
