use exact_game_host::{FrameClock, HostTime};
use exact_game_mount::{FrameTiming, TargetKind};
use exact_gpu_device::{Presentation, SubmissionId, SurfaceId};
#[path = "stock.rs"]
mod stock;
use stock::*;
fn mix(h: &mut u64, v: u64) {
    *h = h.wrapping_mul(257).wrapping_add(v);
}
fn observe(seed: u64, ops: &[u8], ledger: &Ledger, readings: &[Reading]) {
    let mut h = 0;
    for r in readings {
        match r {
            Reading::Picture {
                id,
                update,
                outcome,
            } => {
                let (grade, at) = match outcome {
                    Presentation::NotReported => (1, 0),
                    Presentation::PresentSkipped => (2, 0),
                    Presentation::Presented { at } => (3, *at),
                };
                for v in [
                    id.0,
                    update.clock.began.0,
                    update.clock.target.0,
                    update.clock.period,
                    grade,
                    at,
                ] {
                    mix(&mut h, v);
                }
            }
            Reading::Input { stamp, shown } => {
                mix(&mut h, stamp.0);
                mix(&mut h, shown.0);
            }
        }
    }
    let c = ledger.counts;
    for v in [
        c.presented,
        c.skipped,
        c.not_reported,
        c.unmeasured,
        ledger.retained() as u64,
    ] {
        mix(&mut h, v);
    }
    print!("{seed} {h} ");
    for x in ops {
        print!("{x:02x}");
    }
    println!();
}
fn main() {
    generated_pictures_answer_once_in_every_order();
    partial_admission_drains_oldest_stamps_first();
}
