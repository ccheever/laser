// Run the same public calls against the stock crate and adapter in both profiles.
mod stream;
use exact_game_audio::*;
use exact_game_core::Tick;
fn bits(x: f32) -> u32 {
    if x.is_nan() {
        f32::NAN.to_bits()
    } else {
        x.to_bits()
    }
}
fn main() {
    for samples in [
        vec![-0.0],
        vec![-0.0; 4],
        vec![0.0, -0.0],
        vec![],
        vec![f32::NAN, 0., 0., 1.],
        vec![0., 1., 0., f32::NAN],
    ] {
        let facts = AudioFacts::from_rendered(&Rendered {
            rate: 48000,
            samples,
            ..Default::default()
        });
        let e = AudioExpect {
            max_dc_offset: Some(-1.0),
            ..Default::default()
        };
        println!(
            "facts {:08x} {:08x} {:?}",
            bits(facts.dc_offset),
            bits(facts.loop_seam_delta),
            facts.check(&e)
        );
    }
    let minus_zero = Level {
        rms: -0.0,
        peak: 0.0,
        clipped: 0,
        silent: true,
    };
    let manual = Rendered {
        levels: vec![(BusId::MASTER, vec![minus_zero])],
        ..Default::default()
    };
    println!(
        "rms {:08x}",
        bits(AudioFacts::from_rendered(&manual).rms_linear)
    );
    if std::env::args().nth(1).as_deref() == Some("facts") {
        return;
    }
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for rate in [
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10,
        11,
        19,
        20,
        320,
        48000,
        u32::MAX,
    ] {
        for n in [0, 1, 31, 32, 33, 64] {
            for stereo in [false, true] {
                let v = vec![0i16; n];
                let samples = if stereo {
                    Samples::stereo(rate, v)
                } else {
                    Samples::mono(rate, v)
                };
                match std::panic::catch_unwind(|| estimate_zero_crossing_hz(&samples)) {
                    Ok(x) => println!("cross {rate} {n} {stereo} {:08x}", bits(x)),
                    Err(e) => {
                        let msg = e
                            .downcast_ref::<String>()
                            .map(String::as_str)
                            .or_else(|| e.downcast_ref::<&str>().copied())
                            .unwrap();
                        println!("cross {rate} {n} {stereo} panic {msg}");
                    }
                }
            }
        }
    }
    std::panic::set_hook(old);
    let mut m = Mixer::new(stream::RATE, &stream::heard_sounds());
    m.push(&stream::batch()).unwrap();
    let mut rendered = Rendered::default();
    for i in 0..3 {
        m.render(Tick(i)..Tick(i + 1), stream::HZ, &mut rendered)
            .unwrap();
        println!(
            "counter {i} {} {} {} {:016x}",
            m.frames_mixed(),
            m.filter_reads(),
            m.queued(),
            rendered.digest()
        );
    }
}
