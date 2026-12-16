// Supplementary timing of the codecs, stock against the K overlay. Not part
// of check.sh. Workloads, fixed before measuring:
//   W1 encode a batch of 2,000,000 commands (Silence, History, Rebuild)
//   W2 decode those 26,000,032 bytes
//   W3 Audio::encode of a bank of 64 mono sounds of 100,000 samples
//   W4 Audio::decode of those bytes
// Each run warms up once, then times 9 repetitions of each workload and
// prints the median nanoseconds and a hash of the output.
use exact_game_audio::*;
use exact_game_core::Tick;
use std::time::Instant;

fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |h, &x| (h ^ x as u64).wrapping_mul(1099511628211))
}
fn median(f: &mut dyn FnMut() -> u64) -> (u128, u64) {
    let check = f();
    let mut times: Vec<u128> = (0..9)
        .map(|_| {
            let t = Instant::now();
            assert_eq!(std::hint::black_box(f()), check);
            t.elapsed().as_nanos()
        })
        .collect();
    times.sort();
    (times[4], check)
}
fn main() {
    let kinds = [AudioKind::Silence, AudioKind::History, AudioKind::Rebuild];
    let batch = Batch {
        rate: 48000,
        hz: 60,
        first: 3,
        history: 9,
        commands: (0..2_000_000)
            .map(|i| AudioCommand::at(Tick(i as u64 / 7), kinds[i % 3].clone()))
            .collect(),
    };
    let bytes = encode(&batch);
    let mut audio = Audio::new();
    for i in 0..64 {
        let data: Vec<i16> = (0..100_000).map(|j| ((i * 7919 + j * 31) % 65536) as u16 as i16).collect();
        audio = audio.sound(&format!("s{i}"), Source::Samples(Samples::mono(44100, data)));
    }
    let bank = audio.encode();
    let w1 = median(&mut || hash(&encode(&batch)));
    let w2 = median(&mut || decode(&bytes).unwrap().commands.len() as u64);
    let w3 = median(&mut || hash(&audio.encode()));
    let w4 = median(&mut || Audio::decode(&bank).unwrap().sounds().count() as u64);
    for (name, (ns, check)) in [("W1", w1), ("W2", w2), ("W3", w3), ("W4", w4)] {
        println!("{name} {ns} {check}");
    }
}
