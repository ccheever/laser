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
    let mut input = Vec::new();
    let mut ends = Vec::new();
    for &id in &slots[..count as usize] {
        let slot = SlotsId(id);
        borrow_write(
            plan,
            slot,
            session.slot(slot).expect("settled root slot"),
            &mut input,
            &mut ends,
        );
    }
    batch(&input, &ends)
}

fn borrow_write(
    plan: &Plan,
    slot: SlotsId,
    value: &Value,
    input: &mut Vec<u8>,
    ends: &mut Vec<u32>,
) {
    input.extend(plan.str(plan.slot(slot).name).as_bytes());
    ends.push(input.len().try_into().unwrap());
    values::encode(value, input);
    ends.push(input.len().try_into().unwrap());
}

fn batch(input: &[u8], ends: &[u32]) -> Vec<Write> {
    let mut bytes = vec![0; input.len() + 32];
    let mut rows = vec![0; 2 * ends.len()];
    loop {
        let n = state_k::ce_state_write_batch(input, ends, &mut bytes, &mut rows).unwrap();
        if n == u32::MAX - 2 {
            bytes.resize(bytes.len() * 2, 0);
            continue;
        }
        assert_eq!(n as usize, ends.len() / 2);
        return rows
            .chunks_exact(4)
            .map(|row| {
                let [a, b, c, source] = <[u32; 4]>::try_from(row).unwrap();
                assert_eq!(source, 0);
                Write {
                    slot: String::from_utf8(bytes[a as usize..b as usize].to_vec()).unwrap(),
                    value: String::from_utf8(bytes[b as usize..c as usize].to_vec()).unwrap(),
                    source: None,
                }
            })
            .collect();
    }
}

pub(super) fn write(plan: &Plan, slot: SlotsId, value: &Value) -> Write {
    let mut input = Vec::new();
    let mut ends = Vec::new();
    borrow_write(plan, slot, value, &mut input, &mut ends);
    batch(&input, &ends).pop().unwrap()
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
