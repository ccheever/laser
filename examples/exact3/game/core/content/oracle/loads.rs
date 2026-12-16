// Built with the pinned lifecycle test module, before any adapter is installed.
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("CONTENT_ABI"));
}

fn sample(sim: &Sim, dst: &mut [u64]) {
    let bytes = &sim.world().resource::<Blob>().0;
    dst[0] = Sim::inspect(&sim.save()).unwrap().content[0].1;
    dst[1] = bytes.len() as u64;
    dst[2] = bytes
        .iter()
        .fold(0u64, |v, b| v.wrapping_mul(257).wrapping_add(u64::from(*b)));
}
fn main() {
    const SEED: u64 = 0x6ba0_379f_13df_2519;
    let mut state = SEED;
    let mut draw = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut accepted = 0;
    let mut total = 0;
    for i in 0..1_000_000 {
        let x = draw();
        let tick = (x >> 8) % 6;
        let n = 1 + x as usize % 64;
        let mut a = vec![17; n];
        let mut b = vec![29; n];
        for v in a.iter_mut().skip(1).chain(b.iter_mut().skip(1)) {
            *v = draw() as u8;
        }
        let first = encode(&Blob(a));
        let second = encode(&Blob(b));
        let source = Content::default();
        let a = source.add(first.clone());
        let b = source.add(second.clone());
        let mut sim = start::<0>(&source, a);
        edit(&mut sim, Blob::ID, b, tick).unwrap();
        let mut save = sim.save();
        let partial = Content::default();
        let mut wire = &second[..];
        let mut src = &source;
        match (x >> 12) & 3 {
            0 => {
                partial.add(first.clone());
                src = &partial;
                wire = &[];
            }
            1 => save.truncate(draw() as usize % save.len()),
            2 => save.push(draw() as u8),
            _ => {}
        }
        let mut expect = [0; 10];
        let status = match Sim::load_with::<Supplied>(&save, src) {
            Ok(mut live) => {
                live.hold_confirmation();
                let checkpoint = live.checkpoint();
                sample(&live, &mut expect);
                live.step(tick + 1);
                sample(&live, &mut expect[3..]);
                live.restore(&checkpoint).unwrap();
                sample(&live, &mut expect[6..]);
                expect[9] = live.content_work().resolutions;
                accepted += 1;
                0
            }
            Err(LoadError::Content(err)) => err.data.code[1..].parse().unwrap(),
            // The closed save projection exposes a single malformed input status.
            Err(_) => 8,
        };
        let mut actual = [0; 10];
        let result = k::gc_content_restore_blob(
            Blob::ID,
            &save,
            &first,
            wire,
            &[tick, Blob::ID, b],
            &mut [0; 136],
            &mut [0; 68],
            &mut actual,
        )
        .unwrap();
        assert_eq!(
            (status, expect),
            (result, actual),
            "seed={SEED:x} case={i} save={save:02x?} first={first:02x?} second={wire:02x?}"
        );
        total += 1;
    }
    println!("loads {total} {accepted}");
}
