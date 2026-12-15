use super::*;
use exact_plan::{SlotsId, Value};

mod values;

pub(super) fn initial_writes<const DATA: bool, const SELECT: u32>(
    plan: &Plan,
    session: &Session<DATA, SELECT>,
) -> Vec<Write> {
    let owners: Vec<_> = plan.slots.iter().map(|s| s.owner.is_some() as u8).collect();
    let mut slots = vec![0; owners.len()];
    let count = state_k::ce_initial_writes(&owners, &mut slots).unwrap();
    slots[..count as usize]
        .iter()
        .map(|&id| {
            let slot = SlotsId(id);
            write(plan, slot, session.slot(slot).expect("settled root slot"))
        })
        .collect()
}

pub(super) fn write(plan: &Plan, slot: SlotsId, value: &Value) -> Write {
    let name = plan.str(plan.slot(slot).name).as_bytes();
    let mut encoded = Vec::new();
    values::encode(value, &mut encoded);
    let mut bytes = vec![0; name.len() + encoded.len() + 32];
    loop {
        let n = state_k::ce_write(name, &encoded, &mut bytes).unwrap();
        if n == u32::MAX - 2 {
            bytes.resize(bytes.len() * 2, 0);
            continue;
        }
        assert!(n as usize <= bytes.len());
        bytes.truncate(n as usize);
        let text = bytes.split_off(name.len());
        return Write {
            slot: String::from_utf8(bytes).unwrap(),
            value: String::from_utf8(text).unwrap(),
            source: None,
        };
    }
}

pub(super) fn record_with_arrival(
    turns: &mut Vec<Turn>,
    index: u64,
    url: &str,
    cause: Cause,
    verdict: Verdict,
    writes: Vec<Write>,
    effects: exact_core_plan::WorkEvents,
    arrival: Option<Arrival>,
) {
    let mut row = [0; 11];
    let mut bytes = vec![0; url.len()];
    let mut lists = [Some(effects.released), Some(effects.cancelled)];
    let mut causes = [Some(cause)];
    let mut batches = [Some(writes)];
    let a = arrival.map_or(0, |x| !x.ms().to_bits());
    let b = arrival
        .and_then(|x| x.observed_ms())
        .map_or(0, |x| !x.to_bits());
    assert_eq!(
        state_k::ce_record(
            &mut row,
            0,
            index,
            1,
            1,
            verdict as u32,
            1,
            2,
            url.as_bytes(),
            &mut bytes,
            a,
            b
        )
        .unwrap(),
        0
    );
    bytes.truncate(row[7] as usize);
    let arrival = (row[8] != 0).then(|| {
        let x = Arrival::try_from(f64::from_bits(!row[8])).unwrap();
        if row[9] == 0 {
            x
        } else {
            x.with_observation(f64::from_bits(!row[9])).unwrap()
        }
    });
    turns.push(Turn {
        index: row[0],
        cause: causes[row[1] as usize - 1].take().unwrap(),
        reads: Vec::with_capacity(row[2] as usize),
        writes: batches[row[3] as usize - 1].take().unwrap(),
        verdict: Verdict::ALL[row[4] as usize],
        released: lists[row[5] as usize - 1].take().unwrap(),
        cancelled: lists[row[6] as usize - 1].take().unwrap(),
        url: String::from_utf8(bytes).unwrap(),
        arrival,
    });
}
