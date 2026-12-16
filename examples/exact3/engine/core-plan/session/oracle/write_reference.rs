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

fn output(scope: ActionIntents) -> Result<ActionIntents, ()> {
    include!("stock_action_output.rs")
}

pub fn action_outputs() {
    // All multisets of up to four intent rows. Positions are one-based
    // payload loans. Repeated slots retain insertion order.
    use exact_core_data::Send;
    for n in 0..=4 {
        for mut word in 0..5usize.pow(n) {
            let mut keys = Vec::new();
            let mut queries = Vec::new();
            let mut mutations = Vec::new();
            let mut scope = ActionIntents::default();
            for i in 0..n as usize {
                match word % 5 {
                    0 => {
                        let slot = if i%2==0 {u32::MAX} else {1};
                        keys.push(slot as u64);
                        scope.writes.push((SlotsId(slot), Value::Number(keys.len() as f64)));
                    }
                    1 => scope.journal.push((scope.journal.len()+1).to_string()),
                    2 => {
                        let id = usize::MAX-4+i;
                        scope.demands.insert(id, Demand::Refresh);
                        queries.extend([id as u64, 4]);
                    }
                    3 => {
                        let index = usize::MAX-i;
                        mutations.push(index as u64);
                        scope.sends.push(Send{pc:mutations.len(),index,source:exact_plan::StrId(1),args:vec![]});
                    }
                    _ => scope.commands.push(((scope.commands.len()+1).to_string(),vec![])),
                }
                word/=5;
            }
            scope.did_reset = n%2==0;
            let fields=[keys.len() as u64, scope.journal.len() as u64, queries.len() as u64,
                        scope.commands.len() as u64, scope.did_reset.into()];
            keys.extend(queries);
            keys.extend(mutations);
            let accepted=output(scope).unwrap();
            let mut rows=vec![accepted.did_reset.into(),0];
            for (slot,value) in accepted.writes {
                let Value::Number(loan)=value else {unreachable!()};
                rows.extend([loan as u64,slot.0.into()]);
            }
            for line in accepted.journal { rows.extend([(1<<32)|line.parse::<u64>().unwrap(),0]); }
            for (index,demand) in accepted.demands {
                assert!(demand==Demand::Refresh);
                rows.extend([(2<<32)|4,index as u64]);
            }
            for send in accepted.sends {rows.extend([(3<<32)|send.pc as u64,send.index as u64]);}
            for (name,_) in accepted.commands { rows.extend([(4<<32)|name.parse::<u64>().unwrap(),0]); }
            assert!(accepted.head.is_none());
            rows[1]=(rows.len()/2-1) as u64;
            super::record("action_output",151,"",&keys,&fields,0,&rows);
        }
    }
}
