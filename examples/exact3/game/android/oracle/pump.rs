use exact_game_android::*;
use exact_game_host::{FrameClock, HostTime};
use exact_game_mount::{FrameTiming, Reading, TargetKind};
use exact_gpu_device::{Presentation, SubmissionId};
use std::io::Write;
include!(env!("GA_PICTURES"));
pub fn answers() {
    let mut dst = std::fs::File::create("pump.bin").unwrap();
    let mut seed = 472;
    let mut traces = vec![
        vec![queued(1), shown(2)],
        vec![shown(1), queued(2)],
        vec![shown(2), queued(1)],
        vec![
            skipped(1),
            Reading::Input {
                stamp: HostTime(1),
                shown: HostTime(2),
            },
            shown(2),
            queued(3),
        ],
        vec![skipped(1), queued(2), shown(3)],
        vec![skipped(1), skipped(2)],
        vec![],
        vec![queued(0), shown(0), shown(u64::MAX)],
    ];
    for _ in 0..32 {
        traces.push(
            (0..8)
                .map(|_| {
                    let id = u64::from(super::random(&mut seed) % 8);
                    match super::random(&mut seed) % 3 {
                        0 => shown(id),
                        1 => queued(id),
                        _ => skipped(id),
                    }
                })
                .collect(),
        );
    }
    for trace in traces {
        let mut first = None;
        for (i, row) in trace.iter().enumerate() {
            let (id, kind) = match row {
                Reading::Picture { id, outcome, .. } => (
                    id.0,
                    match outcome {
                        Presentation::NotReported => 2,
                        Presentation::Presented { .. } => 1,
                        _ => 0,
                    },
                ),
                _ => (0, 0),
            };
            Pictured::latch(&mut first, row);
            let code = |p: Option<Pictured>| p.map_or(0, |p| p as u8 + 1);
            let current = first.map_or(0, |p| p.0 .0);
            let pending = match i % 4 {
                0 => None,
                1 => Some(current),
                2 => Some(current.saturating_sub(1)),
                _ => Some(current.saturating_add(1)),
            };
            let settled = Pictured::settled(first, pending.map(SubmissionId));
            let refused = Pumped {
                ended: false,
                overflow: i,
            }
            .refuse_overflow()
            .is_err();
            dst.write_all(&[
                i as u8,
                kind,
                code(first.map(|p| p.1)),
                pending.is_some() as u8,
                code(settled),
                refused as u8,
            ])
            .unwrap();
            for n in [id, current, pending.unwrap_or(0)] {
                dst.write_all(&n.to_le_bytes()).unwrap();
            }
        }
    }
}
