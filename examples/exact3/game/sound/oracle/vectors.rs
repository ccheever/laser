use exact_game_audio::Audio;
use exact_game_session::Session;
use exact_game_sound::Sound;
fn main() {
    let mut owner = Session::new(0, 0);
    let bank = Audio::new().bus("effects");
    let mut s = Sound::new(&bank, owner.reader());
    assert!(std::ptr::eq(s.reader(), s.reader()));
    s.sounds();
    let bytes = bank
        .encode()
        .iter()
        .map(|b| format!("\\x{b:02x}"))
        .collect::<String>();
    println!("@export_abi\npub fn test_bank() -> bool:\n\tvar buf: FixedArray[u8, {}]=fixed_new()\n\tif snd_copy(src: b\"{bytes}\", edit dst: buf.as_mut_slice())!={}: return false",s.output.len(),s.output.len());
    for (i, b) in s.output.iter().enumerate() {
        println!("\tif buf[{i}]!={b}: return false")
    }
    println!("\treturn true");
    trace(s);
}
use exact_game_audio::{AudioKind, SoundId};
use exact_game_core::{
    Delivery, Game, Identity, Input, Policy, Registration, Settings, Sim, World,
};
use exact_game_session::{Entry, Unread};
struct Bells;
impl Game for Bells {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(exact_game_audio::list())
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(w: &mut World, _: &Input, _: &()) {
        exact_game_audio::play(w, SoundId::named("bell"));
    }
}
fn trace(mut sound: Sound) {
    let mut sim = Sim::new::<Bells>((), 9, Identity::default()).unwrap();
    let mut delivery = Delivery::new(sim.lifetime());
    println!(
        "@export_abi\npub fn test_history() -> bool:
\tvar s: FixedArray[u64,10]=fixed_new()
\tvar c: FixedArray[u64,6]=fixed_new()
\tlet _=snd_init(edit s: s.as_mut_slice(), edit counts: c.as_mut_slice(), token: 17)
\tif snd_reader(s.as_slice())!=17: return false"
    );
    let mut seed = 815u32;
    for (i, (op, h, lost)) in [
        (0, 0, 0),
        (48000, 0, 0),
        (0, 0, 0),
        (0, 2, 0),
        (0, 2, 5),
        (1, 2, 0),
        (0, 3, 7),
        (44100, 3, 0),
        (2, 3, 0),
        (24000, 3, 0),
    ]
    .into_iter()
    .enumerate()
    {
        if op == 1 {
            sound.close();
            println!("\tif not snd_close(edit s: s.as_mut_slice()): return false");
        } else if op != 0 {
            let rate = if op == 2 { 0 } else { op };
            sound.open(rate);
            println!("\tlet _=snd_open(edit s: s.as_mut_slice(), rate: {rate})");
        }
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = u64::from(seed % 4 + 1);
        sim.advance(n, &Settings::default());
        let mut entries = vec![Entry::Replaced { old: 123, new: h }];
        let mut live = 0;
        for (j, out) in sim
            .deliver(&mut delivery, Policy::Live)
            .unwrap()
            .into_iter()
            .enumerate()
        {
            let history = if j % 3 == 2 {
                99
            } else {
                live += 1;
                h
            };
            entries.push(Entry::Out { history, out });
        }
        assert_eq!(entries.len(), 1 + n as usize);
        sound.take(
            &sim,
            Unread {
                entries: &entries,
                history: h,
                lost,
            },
        );
        println!(
            "\t// batch {i} {:?} ledger {:?}",
            sound.output,
            sound.ledger.words()
        );
        let active = !sound.output.is_empty();
        let batch = exact_game_audio::decode(&sound.output).ok();
        assert_eq!(batch.is_some(), active);
        let start = batch
            .as_ref()
            .and_then(|b| b.commands.first())
            .filter(|p| matches!(p.kind, AudioKind::History));
        let action = if start.is_some() { 2 } else { active as u32 };
        println!("\tif snd_take(edit s: s.as_mut_slice(), edit counts: c.as_mut_slice(), history: {h}, lost: {lost}, tick: {}, hz: {})!={action}: return false",sim.tick().0,sim.world().hz());
        if let Some(cmd) = start {
            let b = batch.as_ref().unwrap();
            println!(
                "\tif s[8]!={} or s[1]!={} or s[9]!={} or s[6]!=0 or s[7]!=0: return false",
                cmd.at.0, b.rate, b.hz
            );
        }
        println!("\tvar live{i}: u64=0\n\tvar stale{i}: u64=0");
        for e in entries {
            let (d, history) = match e {
                Entry::Out { history, .. } => (true, history),
                _ => (false, h),
            };
            for (now, label) in [(true, "live"), (false, "stale")] {
                println!("\tif snd_entry(s: s.as_slice(), delivery: {d}, history: {history}, now: {now}): {label}{i}+=1");
            }
        }
        println!("\tif live{i}!={live}: return false\n\tif snd_accept(s: s.as_slice(), edit counts: c.as_mut_slice(), stale: stale{i}, live: live{i}, paused: false)!={active}: return false");
        if active {
            for _ in 0..live {
                println!(
                    "\tif not snd_record(edit counts: c.as_mut_slice(), play: true): return false"
                );
            }
            println!("\tif snd_finish(edit s: s.as_mut_slice(), edit counts: c.as_mut_slice(), serial: {}, revision: {}, beyond: {})!=131328: return false",sim.looks().serial(),sim.world().revision().0,sound.ledger.beyond());
        }
        for (j, v) in sound.counts.iter().enumerate() {
            println!("\tif c[{j}]!={v}: return false");
        }
    }
    println!("\treturn true");
}
