use exact_core_eval::Demand;
use exact_plan::{SlotsId, Value};
use std::collections::BTreeMap;

include!("stock_intents.rs");

mod turns {
    use super::*;
    include!("stock_refresh.rs");
    pub(super) fn refresh(keys: &[usize]) -> ActionIntents {
        refresh_rows(keys)
    }
}

fn slots(writes: Vec<(SlotsId, Value)>, journal: Vec<String>) -> Result<ActionIntents, ()> {
    include!("stock_writes.rs")
}

fn queue(index: usize) -> Result<ActionIntents, ()> {
    include!("stock_head.rs")
}

fn trace(producer: u64, keys: &[u64], lines: usize, intent: ActionIntents) {
    let mut result = vec![0];
    for (slot, value) in intent.writes {
        let Value::Number(loan) = value else { panic!("unexpected write") };
        result.extend([u64::from(slot.0), loan as u64]);
    }
    for line in intent.journal {
        result.extend([0, line.parse().unwrap()]);
    }
    for (id, demand) in intent.demands {
        assert!(demand == Demand::Refresh);
        result.extend([id as u64, 4]);
    }
    if let Some(head) = intent.head {
        result.extend([head as u64, 0]);
    }
    assert!(intent.sends.is_empty() && intent.commands.is_empty() && !intent.did_reset);
    result[0] = (result.len()/2) as u64;
    super::record("local_writer", 143, "", keys, &[producer, lines as u64], 0, &result);
}

pub fn cases() {
    trace(0,&[],0,ActionIntents::default());
    let keys = [0, u32::MAX as u64, 1 << 32, u64::MAX];
    for key in keys {
        trace(1, &[key], 0, queue(key as usize).unwrap());
    }
    for n in 0..=4 {
        for mut idx in 0..4usize.pow(n) {
            let resource: Vec<_> = (0..n).map(|_| {
                let key = keys[idx % 4];
                idx /= 4;
                key
            }).collect();
            let rows: Vec<_> = resource.iter().map(|&v| v as usize).collect();
            trace(2, &resource, 0, turns::refresh(&rows));
        }
        for mut idx in 0..3usize.pow(n) {
            let ids: Vec<_> = (0..n).map(|_| {
                let key = [0, 7, u32::MAX as u64][idx % 3];
                idx /= 3;
                key
            }).collect();
            for lines in 0..=4-n as usize {
                let writes = ids.iter().enumerate()
                    .map(|(i,&id)| (SlotsId(id as u32), Value::Number((i+1) as f64))).collect();
                let journal = (1..=lines).map(|i| i.to_string()).collect();
                trace(3, &ids, lines, slots(writes, journal).unwrap());
            }
        }
    }
}
