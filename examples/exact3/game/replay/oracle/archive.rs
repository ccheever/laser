mod capsule {
    use exact_game_core::{data, InputEvent};
    #[derive(Clone, exact_game_core::Data)]
    pub struct FrameData(pub u64, #[data(owned)] pub Vec<InputEvent>);
}
mod archive {
    use exact_game_core::{
        data::{self, Data, Reader, Writer},
        Tick,
    };
    use exact_game_replay::{Frame, Record};
    include!("original_archive.rs");
    include!("round_chunk.rs");
    pub fn sample() {
        for bytes in [
            fixture(&[], &[], 22),
            fixture(&[0], &[], 22),
            fixture(&[], &[0], 22),
            fixture(&[], &[], 30),
            fixture(&[], &[], 21),
            fixture(&[], &[], 511),
        ] {
            let mut row = vec![decoded(&bytes).is_ok() as u8];
            row.extend(bytes);
            super::vector("archive", &row);
        }
        let mut sim = super::still();
        let mut h = super::History::start(&mut sim, None).unwrap();
        for i in 0..=12 {
            if i % 2 == 0 {
                h.input(&mut sim, super::press(i)).unwrap();
            }
            h.before(&mut sim).unwrap();
            sim.step(1);
            h.after(&mut sim).unwrap();
        }
        let capsule = h.capsule().unwrap();
        for t in [0, 1, 2, 4, 5, 12, 13, 14] {
            let result = h.at(Tick(t));
            let mut row = vec![t, super::status(&result), result.map_or(0, |v| v.1)];
            row.extend(capsule.records().iter().map(|r| r.tick.0));
            super::words("play", &row);
        }
    }
}
