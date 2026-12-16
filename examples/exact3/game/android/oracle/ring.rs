use exact_game_android::FrameReading;
use std::{cell::RefCell, io::Write, rc::Rc};
#[cfg(not(ga_mixed))]
include!(env!("GA_RING"));
#[cfg(ga_mixed)]
use exact_game_android::Readings;
pub fn answers() {
    let mut f = std::fs::File::create("ring.bin").unwrap();
    let mut seed = 240;
    for capacity in [0, 1, 2, 3, 7, 16] {
        let r = Readings::<FrameReading>::new(capacity);
        let reader = r.clone();
        for i in 0..40 {
            let item = FrameReading {
                index: i,
                frame_ns: super::random(&mut seed).into(),
                through_submit_ns: super::random(&mut seed).into(),
                picture: i % 3 == 0,
            };
            r.push(item);
            let (written, lost) = reader.counts();
            let kept = reader.kept();
            f.write_all(&[
                capacity as u8,
                i as u8,
                written as u8,
                lost as u8,
                kept.len() as u8,
            ])
            .unwrap();
            f.write_all(&(item.frame_ns as u32).to_le_bytes()).unwrap();
            f.write_all(&(item.through_submit_ns as u32).to_le_bytes())
                .unwrap();
            let mut digest = 0u64;
            for sample in kept {
                digest = digest.rotate_left(9)
                    ^ sample.index
                    ^ (sample.frame_ns << 32)
                    ^ sample.through_submit_ns
                    ^ u64::from(sample.picture);
            }
            f.write_all(&digest.to_le_bytes()).unwrap();
        }
    }
}
