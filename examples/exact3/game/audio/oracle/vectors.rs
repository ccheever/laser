use super::stream;
use exact_game_audio::*;
use exact_game_core::Tick;
use std::fmt::Write;
pub(crate) fn literal(src: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in src {
        write!(s, "\\x{b:02x}").unwrap();
    }
    s.push('"');
    s
}
pub(crate) fn start(name: &str) {
    println!("@export_abi\npub fn test_ga_{name}() -> bool:\n\tfacets no_gc, fuel");
}
pub fn emit() {
    more();
    crate::boundaries::emit();
    let dir = std::env::var("S").unwrap();
    let mut fixed = String::new();
    for (name, bytes) in [
        ("PLAIN", stream::sounds().encode()),
        ("HEARD", stream::heard_sounds().encode()),
        ("FIXED_BATCH", encode(&stream::batch())),
    ] {
        writeln!(fixed, "const GA_{name}: Slice[u8]={}", literal(&bytes)).unwrap();
    }
    std::fs::write(format!("{dir}/fixed.lsrk"), fixed).unwrap();
    std::fs::write(
        format!("{dir}/digests"),
        format!("{:016x} {:016x}", stream::digest(), stream::heard_digest()),
    )
    .unwrap();
    let mut commands = stream::commands();
    commands.truncate(3);
    for (i, c) in commands.iter_mut().enumerate() {
        c.at = Tick(0);
        c.offset = i as u32;
    }
    let batch = Stream::begin(1, Tick(0), 48000, 3000).batch(commands);
    let tone = |wave, hz| {
        Source::Oscillator(Oscillator {
            wave,
            hz,
            seconds: 0.5,
            envelope: Envelope {
                attack: 0.0,
                decay: 0.05,
                sustain: 0.6,
                release: 0.1,
            },
        })
    };
    let normal = Audio::new()
        .bus("music")
        .bus("effects")
        .sound("sine", tone(Wave::Sine, 330.))
        .sound("triangle", tone(Wave::Triangle, 196.));
    let heard = normal.clone().filter("sine", Filter::high_pass(500.));
    for (name, bank) in [("plain", normal), ("heard", heard)] {
        let mut mixer = Mixer::new(48000, &bank);
        mixer.push(&batch).unwrap();
        let mut out = Rendered::default();
        mixer.render(Tick(0)..Tick(1), 3000, &mut out).unwrap();
        start(name);
        println!("\tvar dst: FixedArray[f32,32]=fixed_new()");
        println!(
            "\tlet d=ga_replay(src: {}, batch: {}, ticks: 1, edit dst: dst.as_mut_slice())",
            literal(&bank.encode()),
            literal(&encode(&batch))
        );
        println!("\tif d!={}: return false", out.digest());
        for (i, x) in out.samples.iter().enumerate() {
            println!("\tif f32_to_bits(dst[{i}])!={}: return false", x.to_bits())
        }
        println!("\treturn true");
    }
}
fn check_bytes(actual: &str, bytes: &[u8], tag: &str) {
    println!("\tlet {tag}={}\n\tif {actual}!={}: return false\n\tfor i in 0..<{}:\n\t\tif buf[i]!={tag}[i]: return false",literal(bytes),bytes.len(),bytes.len());
}
fn more() {
    use exact_game_core::{CueKey, Entity};
    start("domains");
    println!("\tlet d=ga_div32(hi: 2147483647, lo: 4294967295, divisor: 0)\n\tlet c=ga_ceil64(hi: 2147483647, lo: 4294967295, d: 0)");
    println!("\tif d.valid!=0 or c.valid!=0: return false\n\tif ga_slot(2147483647)!=GD_NONE or ga_bus(2147483647)!=GD_NONE: return false");
    println!("\tif gm_exact_track_past(tick_lo: 0, tick_hi: 1, start_lo: 2, start_hi: 16): return false\n\treturn gm_exact_colour_channel(a: 2, b: 16, w: 2147483647)==GD_NONE");
    start("math");
    for (i, (n, d)) in [
        (u128::MAX, u64::MAX),
        (u128::MAX - 7, 44100),
        (1u128 << 64, 3),
        ((u128::MAX >> 32) + 1, 4294967295),
        (11, 800),
    ]
    .into_iter()
    .enumerate()
    {
        let (a, b) = (n >> 64, n as u64);
        let wide = n.div_ceil(d as u128);
        let small = n / (d as u32 as u128);
        println!("\tlet a{i}=ga_ceil64(hi: {a}, lo: {b}, d: {d})\n\tif a{i}.valid!=1 or a{i}.hi!={} or a{i}.lo!={}: return false",wide>>64,wide as u64);
        println!("\tlet b{i}=ga_div32(hi: {a}, lo: {b}, divisor: {})\n\tif b{i}.valid!=1 or b{i}.hi!={} or b{i}.lo!={}: return false",d as u32,small>>64,small as u64);
    }
    let mut seed = 181u32;
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = (seed % 16777216) as f32 / 65536.;
        println!(
            "\tif ga_fixed(f32_from_bits({}))!={}: return false",
            x.to_bits(),
            Gain::new(x).0
        );
        println!(
            "\tif f32_to_bits(ga_ratio({seed}))!={}: return false",
            Gain(seed).to_f32().to_bits()
        );
    }
    for name in ["", "master", "π/鼓"] {
        println!(
            "\tif ga_named({})!={}: return false",
            literal(name.as_bytes()),
            SoundId::named(name).0
        );
    }
    println!("\treturn ga_fixed(256.0)==4294967295");
    start("ledger");
    let mut ledger = Ledger::new();
    println!("\tvar s: FixedArray[u64,3]=fixed_new()\n\tvar w: FixedArray[u64,40]=fixed_new()\n\tif ga_ledger_init(edit state: s.as_mut_slice(), seed: 0)!={}: return false",LEDGER*5);
    for (i, (t, src)) in [
        (7, true),
        (3, false),
        (7, false),
        (0, true),
        (3, true),
        (7, true),
    ]
    .into_iter()
    .enumerate()
    {
        let e = Entity {
            index: i as _,
            generation: 1,
        };
        ledger.push(CueKey {
            tick: Tick(t),
            kind: 7,
            source: src.then_some(e),
            n: i as _,
        });
        println!("\tlet push{i}=ga_ledger_push(edit state: s.as_mut_slice(), edit rows: w.as_mut_slice(), tick: {t}, kind: 7, present: {}, source: {}, ordinal: {i})",src as u32, if src{((i as u64)<<32)|1}else{0});
    }
    for (i, x) in ledger.words().iter().enumerate() {
        println!("\tif w[{i}]!={x}: return false");
    }
    println!("\tvar snapshot: FixedArray[u64,40]=fixed_new()\n\tvar empty: FixedArray[u64,3]=fixed_new()\n\tlet saved=ga_ledger_words(state: s.as_slice(), rows: w.as_slice(), edit snapshot: snapshot.as_mut_slice())");
    ledger.clear();
    let empty = Ledger::new();
    println!("\tif ga_ledger_clear(edit state: s.as_mut_slice())!=0 or s[0]!={} or s[1]!={}: return false",ledger.keys().len(),ledger.beyond());
    let equal="ga_ledger_equal(left: s.as_slice(), right: empty.as_slice(), a: w.as_slice(), b: w.as_slice(), last_a: snapshot.as_slice().take(saved), last_b: w.as_slice().take(0))";
    println!("\tif {equal}!={}: return false", ledger == empty);
    ledger.words();
    println!("\tlet updated=ga_ledger_words(state: s.as_slice(), rows: w.as_slice(), edit snapshot: snapshot.as_mut_slice())\n\treturn {}=={}",equal.replace("saved","updated"),ledger==empty);
    start("retry");
    let mut s = Stream::begin(9, Tick(13), 48000, 60);
    let refused = s.batch([stream::commands()[2].clone()]);
    let placed = s.placed().len();
    let retry = s.retry(&refused, []);
    println!("\tvar s: FixedArray[u64,9]=fixed_new()\n\tvar p: FixedArray[u64,1]=fixed_new()\n\tvar undo: FixedArray[u64,2]=fixed_new()\n\tvar h: FixedArray[u64,5]=fixed_new()\n\tvar w: FixedArray[u64,32]=fixed_new()\n\tw[2]=1\n\tw[4]=4294967296\n\tw[23]=1");
    println!("\tlet init=ga_stream_begin(edit state: s.as_mut_slice(), history: 9, origin: 13, rate: 48000, hz: 60)");
    println!("\tif ga_batch(edit state: s.as_mut_slice(), edit places: p.as_mut_slice(), edit undo: undo.as_mut_slice(), rows: w.as_slice(), edit header: h.as_mut_slice())!=1: return false\n\tif s[6]!={placed}: return false");
    println!("\tif not ga_retry(edit state: s.as_mut_slice(), edit places: p.as_mut_slice(), undo: undo.as_slice(), history: 9, first: 0, origin: 13, count: {}): return false",refused.commands.len());
    println!("\tif ga_batch(edit state: s.as_mut_slice(), edit places: p.as_mut_slice(), edit undo: undo.as_mut_slice(), rows: w.as_slice().take(0), edit header: h.as_mut_slice())!=1: return false\n\treturn h[4]=={} and s[6]=={} and h[1]=={}",retry.first,s.placed().len(),retry.commands[0].at.0);
    start("receipt");
    let mut m = Mixer::new(48000, &Audio::new());
    let mut command = AudioCommand::at(Tick(3), AudioKind::Silence);
    command.offset = 801;
    let refusal = m
        .push(&Stream::begin(1, Tick(0), 48000, 60).batch([command]))
        .unwrap_err();
    let mut receipt = Receipt::default();
    receipt.write(&refusal);
    println!("\tvar buf: FixedArray[u8,256]=fixed_new()\n\tvar a: FixedArray[u64,4]=fixed_new()\n\tvar b: FixedArray[u64,4]=fixed_new()\n\ta[0]=1\n\ta[1]=3\n\tb[0]=800\n\tb[1]=801");
    let params="code: 457, args: a.as_slice(), why: 458, nested: b.as_slice(), text: b\"\", edit dst: buf.as_mut_slice()";
    println!("\tlet size=ga_receipt({params})");
    check_bytes("size", &receipt.bytes, "raw");
    println!("\tlet length=ga_display({params})");
    check_bytes("length", refusal.to_string().as_bytes(), "message");
    println!("\treturn true");
    start("facts");
    let out = Rendered {
        rate: 48000,
        samples: vec![0.75, -0.5, 1., 1.],
        levels: vec![(
            BusId::MASTER,
            vec![Level {
                peak: 2.125,
                rms: 0.75,
                clipped: 3,
                silent: false,
            }],
        )],
        ..Default::default()
    };
    let facts = AudioFacts::from_rendered(&out);
    let expect = AudioExpect {
        max_loop_seam: Some(0.125),
        max_onset_latency: Some((0, 10)),
        ..AudioExpect::clean_audible()
    };
    let errors = facts.check(&expect).unwrap_err();
    println!("\tvar f: FixedArray[u64,15]=fixed_new()\n\tvar e: FixedArray[u64,7]=fixed_new()\n\tvar l: FixedArray[u64,4]=fixed_new()\n\tvar v: FixedArray[f32,4]=fixed_new()\n\tvar buf: FixedArray[u8,256]=fixed_new()");
    for (i, x) in out.samples.iter().enumerate() {
        println!("\tv[{i}]=f32_from_bits({})", x.to_bits());
    }
    println!(
        "\tl[0]={}\n\tl[1]={}\n\tl[2]=3",
        2.125f32.to_bits(),
        0.75f32.to_bits()
    );
    println!("\tlet shape=ga_facts(rate: 48000, samples: v.as_slice(), levels: l.as_slice(), onsets: l.as_slice().take(0), dropped: 0, late: 0, edit dst: f.as_mut_slice())");
    for (i, x) in [
        (2, facts.duration_seconds),
        (3, facts.peak_linear),
        (4, facts.peak_dbfs),
        (5, facts.rms_linear),
        (6, facts.rms_dbfs),
        (9, facts.dc_offset),
        (10, facts.loop_seam_delta),
    ] {
        println!("\tif f[{i}]!={}: return false", x.to_bits());
    }
    println!("\tlet clean=ga_clean_audible(edit e: e.as_mut_slice())\n\te[0]=e[0]|68\n\te[1]={}\n\te[6]=10",0.125f32.to_bits());
    for (i, err) in errors.iter().enumerate() {
        println!("\tlet n{i}=ga_finding(f: f.as_slice(), e: e.as_slice(), ordinal: {i}, edit dst: buf.as_mut_slice())");
        check_bytes(&format!("n{i}"), err.as_bytes(), &format!("msg{i}"));
    }
    println!("\treturn ga_finding(f: f.as_slice(), e: e.as_slice(), ordinal: {}, edit dst: buf.as_mut_slice())==0",errors.len());
    use MaterialProfile::*;
    for (i, m) in [Terracotta, Wood, Stone, Glass, Metal]
        .into_iter()
        .enumerate()
    {
        start(&format!("impact_{i}"));
        let sound = synthesize_modal_impact(ModalImpact {
            duration_s: 0.02,
            rate: 8000,
            ..ModalImpact::new(m, 0.5, 0.8)
        });
        let pcm: Vec<u8> = sound.data.iter().flat_map(|x| x.to_le_bytes()).collect();
        println!("\tvar mix: FixedArray[f32,160]=fixed_new()\n\tvar pcm: FixedArray[i32,160]=fixed_new()\n\tlet bytes={}",literal(&pcm));
        println!("\tif ga_synthesize(material: {i}, rate: 8000, size_scale: 0.5, force: 0.8, edit mix: mix.as_mut_slice(), edit pcm: pcm.as_mut_slice())!={}: return false",sound.data.len());
        println!("\tfor j in 0..<160:\n\t\tlet x=as_u32(pcm[j])\n\t\tif as_u8(x)!=bytes[j*2] or as_u8(x>>8)!=bytes[j*2+1]: return false");
        println!(
            "\treturn f32_to_bits(ga_crossings(rate: 8000, pcm: pcm.as_slice()))=={}",
            estimate_zero_crossing_hz(&sound).to_bits()
        );
    }
}
