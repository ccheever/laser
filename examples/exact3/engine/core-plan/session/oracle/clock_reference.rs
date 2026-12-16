use exact_core::SlotId;
use exact_core_plan::live_time::TimeContext;
use std::collections::BTreeMap;

include!("stock_clock.rs");

fn bits(id: SlotId) -> u64 {
    u64::from(id.slot) | (u64::from(id.generation) << 32)
}

pub fn cases() {
    let ids = [(4, 7), (0, 5), (1, 0), (4, 2), (u32::MAX, 1)]
        .map(|(slot, generation)| SlotId {slot, generation});
    for mask in 0..32 {
        for phase in 0..4 {
            let mut clock = LiveTimes::default();
            for (i, id) in ids.iter().enumerate() {
                if mask & (1 << i) == 0 { continue; }
                let due = match phase {
                    0 => None,
                    1 => Some(1000. * (5 - i) as f64),
                    2 if i % 2 == 0 => Some(0.25),
                    3 if i != 3 => Some((i * 19) as f64),
                    _ => None,
                };
                clock.nodes.insert(*id, LiveNode {
                    is_time: true, due, text: ((i+phase) % 3 != 0).then(|| "time".into()),
                    ..Default::default()
                });
            }
            let mut loan = Vec::new();
            for (id, node) in &clock.nodes {
                loan.extend([bits(*id), node.due.is_some() as u64,
                    node.due.unwrap_or_default().to_bits(), node.text.is_some() as u64]);
            }
            for id in ids.into_iter().chain([SlotId {slot: 4, generation: 3}]) {
                let due = clock.due();
                super::record("live_snapshot", 142, "en-US/UTC", &loan,
                    &[bits(id), 5, (phase as f64).to_bits()], 0,
                    &[clock.has_text(id) as u64, due.is_some() as u64, due.unwrap_or_default().to_bits()]);
            }
        }
    }
}
