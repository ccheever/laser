// Small reproducible renders from the unmodified Rust mixer. Each seed
// covers two ticks, a looping stereo voice and an in-flight gain change.
use exact_game_audio::*;
use exact_game_core::{math::Vec3, Tick, Track};

fn literal(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("\\x{b:02x}")).collect()
}

fn main() {
    let mut seed = 0x5e174cc1u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for (i, rate) in [1u32, 7, 999, 1000, 1999, 2000, 48000, u32::MAX]
        .into_iter()
        .enumerate()
    {
        let hz = (rate / 4).max(1);
        let samples: Vec<i16> = (0..10).map(|_| (next() >> 16) as i16).collect();
        let mut bank = Audio::new().sound("clip", Source::Samples(Samples::stereo(rate, samples)));
        if i % 3 == 1 {
            bank = bank.filter("clip", Filter::high_pass(173.));
        }
        let state = VoiceState {
            sound: SoundId::named("clip"),
            bus: BusId::MASTER,
            gain: Track::constant((next() % 8 + 1) as f32 * 0.25),
            pitch: Track::constant((next() % 6 + 1) as f32 * 0.5),
            place: Some(Vec3::new(
                f32::from_bits(0x358637bc + (i % 3) as u32),
                0.,
                0.,
            )),
        };
        let cmd = |tick, kind| AudioCommand::at(Tick(tick), kind);
        let b = Batch {
            history: 1,
            rate,
            hz,
            first: 0,
            commands: vec![
                cmd(0, AudioKind::History),
                cmd(
                    0,
                    AudioKind::Start {
                        key: VoiceKey::Instance(next() as u64),
                        voice: state,
                    },
                ),
                cmd(
                    1,
                    AudioKind::BusGain {
                        bus: BusId::MASTER,
                        gain: Gain(next() % 131073),
                    },
                ),
            ],
        };
        let mut mixer = Mixer::new(rate, &bank);
        mixer.push(&b).unwrap();
        let mut out = Rendered::default();
        mixer.render(Tick(0)..Tick(2), hz, &mut out).unwrap();
        let facts = AudioFacts::from_rendered(&out);
        println!("@export_abi\npub fn test_ga_schedule_{i}() -> bool:\n\tfacets no_gc, fuel");
        println!(
            "\tvar dst: FixedArray[f32,{}]=fixed_new()",
            out.samples.len()
        );
        println!("\tlet d=ga_replay(src: b\"{}\", batch: b\"{}\", ticks: 2, edit dst: dst.as_mut_slice())",literal(&bank.encode()),literal(&encode(&b)));
        println!("\tif d!={}: return false", out.digest());
        for (j, x) in out.samples.iter().enumerate() {
            assert!(x.is_finite());
            println!("\tif ga_bits(dst[{j}])!={}: return false", x.to_bits());
        }
        println!("\tvar f: FixedArray[u64,15]=fixed_new()\n\tvar empty: FixedArray[u64,1]=fixed_new()\n\tlet none=empty.as_slice().take(0)");
        println!("\tlet init=ga_facts(rate: {rate}, samples: dst.as_slice(), levels: none, onsets: none, dropped: 0, late: 0, edit dst: f.as_mut_slice())");
        println!(
            "\treturn f[9]=={} and f[10]=={}",
            facts.dc_offset.to_bits(),
            facts.loop_seam_delta.to_bits()
        );
    }
}
