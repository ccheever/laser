use exact_game_audio::*;
use exact_game_core::{CueKey, Tick};

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for input in [&[][..], &[0u8; 4][..]] {
        let err = Audio::decode(input).unwrap_err();
        println!("debug {err:?}\n{err:#?}");
    }
    for cap in [1usize << 60, usize::MAX / 2, usize::MAX / 2 + 1, usize::MAX] {
        let failed = std::panic::catch_unwind(|| PcmReverseRing::new(cap)).unwrap_err();
        let message = failed
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| failed.downcast_ref::<String>().map(String::as_str))
            .unwrap();
        println!("overflow {cap} {message}");
    }
    for cap in [0usize, 1, 3, 2147483647, 2147483648, 4294967295, 4294967296] {
        let result = std::panic::catch_unwind(|| {
            let mut ring = PcmReverseRing::new(cap);
            ring.push_interleaved(&[1., 2., 3., 4.]);
            let first = (
                ring.capacity_frames(),
                ring.len_frames(),
                ring.read_reversed(0, 3),
            );
            ring.push_interleaved(&[5., 6., 7.]);
            let next = ring.read_reversed(1, usize::MAX);
            let far = ring.read_reversed(usize::MAX, usize::MAX);
            ring.clear();
            (first, next, far, ring.len_frames())
        });
        println!("ring {cap} {:?}", result.unwrap());
    }
    let mut ledger = Ledger::new();
    for n in 0..5000 {
        ledger.push(CueKey {
            tick: Tick(1),
            kind: PLAY.id,
            source: None,
            n,
        });
    }
    println!(
        "full {} {} {}",
        ledger.keys().len(),
        ledger.beyond(),
        ledger.words().len()
    );
    ledger.clear();
    println!(
        "clear {} {} {}",
        ledger.keys().len(),
        ledger.beyond(),
        ledger.words().len()
    );
    for value in [0.03125, -0.03125, 0.09375, -0.09375] {
        let facts = AudioFacts::from_rendered(&Rendered {
            rate: 48000,
            samples: vec![value; 2],
            ..Default::default()
        });
        for limit in [0.01, -0.00005] {
            let check = AudioExpect {
                max_dc_offset: Some(limit),
                ..Default::default()
            };
            println!("tie {value} {limit} {:?}", facts.check(&check));
        }
    }
    for bits in [
        0x80000001, 0, 1, 0x497423ff, 0x49742400, 0x49742401, 0x49742408,
    ] {
        let hz = f32::from_bits(bits);
        for filter in [Filter::low_pass(hz), Filter::high_pass(hz)] {
            println!("filter {bits:x} {:?}", filter.refusal());
        }
    }
}

#[test]
fn public_refusal_debug() {
    let err = Audio::decode(&[0; 4]).unwrap_err();
    let s = format!("{err:?}");
    assert!(s.starts_with(
        "Refused { leaf: Leaf { code: \"E0472\", args: [Unsigned(4), None, None, None], say: 0x"
    ));
    assert!(s.ends_with(" }, why: None }"));
}

#[test]
fn ledger_overflow_and_clear() {
    let mut ledger = Ledger::new();
    assert_eq!(ledger, Ledger::new());
    for n in 0..5000 {
        ledger.push(CueKey {
            tick: Tick(1),
            kind: PLAY.id,
            source: None,
            n,
        });
    }
    assert_eq!((ledger.keys().len(), ledger.beyond()), (4096, 904));
    assert_eq!(ledger.words().len(), 20480);
    ledger.clear();
    assert_eq!(ledger.beyond(), 0);
    assert!(ledger.keys().is_empty() && ledger.words().is_empty());
}

#[test]
fn reverse_stereo() {
    let mut r = PcmReverseRing::new(3);
    r.push_interleaved(&[1., 2., 3., 4.]);
    assert_eq!((r.capacity_frames(), r.len_frames()), (3, 2));
    assert_eq!(r.read_reversed(0, 3), [3., 4., 1., 2.]);
    r.clear();
    assert_eq!(r.len_frames(), 0);
}

#[test]
fn sounds_and_filter() {
    let clip = Samples::mono(48000, vec![1i16; 32]);
    assert_eq!(clip.frames(), 32);
    let source = Source::Samples(clip);
    assert!(source.refusal().is_none());
    let a = Audio::new().sound("sample", source);
    assert_eq!(a.sound_name(SoundId::named("sample")), Some("sample"));
    assert_eq!(a.sounds().count(), 1);
    assert!(Filter::low_pass(1000000.).refusal().is_none());
    assert!(Filter::high_pass(f32::from_bits(0x49742401))
        .refusal()
        .is_some());
    assert!(Distance::default().refusal().is_none());
    assert_eq!(Gain::UNITY.to_f32(), 1.);
    assert_eq!(Mixer::new(48000, &a).frames_mixed(), 0);
}

#[test]
fn refusal_views() {
    let bytes = [0u8; 4];
    let r = Audio::decode(&bytes).unwrap_err();
    assert_eq!(r, Audio::decode(&bytes).unwrap_err());
    let mut receipt = Receipt::default();
    receipt.write(&r);
    assert!(!receipt.bytes.is_empty());
    assert_eq!(batch_refused(&decode(&[]).unwrap_err()).code(), "E0450");
}

#[test]
fn levels_and_modes() {
    let facts = AudioFacts::from_rendered(&Rendered::default());
    assert!(facts.check(&AudioExpect::clean_audible()).is_err());
    let material = std::hint::black_box(MaterialProfile::Wood);
    assert!(!material.modes().is_empty());
    let impact = ModalImpact::new(material, 1., 1.);
    let samples = synthesize_modal_impact(impact);
    assert!(estimate_zero_crossing_hz(&samples) > 0.);
}

#[test]
fn gain_answer() {
    assert_eq!(Gain(32768).to_f32(), 0.5);
}
#[test]
fn pitch_answer() {
    assert_eq!(Pitch(98304).to_f32(), 1.5);
}
#[test]
fn seed_and_silence() {
    assert_ne!(Ledger::seeded(Fault::LedgerAliasesSource), Ledger::new());
    for n in 1..=7 {
        let f = AudioFacts::from_rendered(&Rendered {
            rate: 44100,
            samples: vec![f32::from_bits(0x35800000); n],
            ..Default::default()
        });
        assert!(f.silent);
        let e = AudioExpect {
            require_audible: true,
            ..Default::default()
        };
        assert!(format!("{:?}", f.check(&e))
            .contains("audio mix was silent (peak=0.000001, -120.0 dBFS)"));
    }
}
