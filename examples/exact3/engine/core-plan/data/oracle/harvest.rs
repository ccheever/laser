// Appended as a private test module in a disposable tree. The fixture
// and boot helper come directly from state/door_tests.rs.
use super::*;

#[test]
fn cp_data_vectors() {
    let p = contract::compile(QUEUE).unwrap();
    for available in 0..=2 {
        let mut s = boot(&p);
        s.action(ActionsId(0), &[]).unwrap();
        s.action(ActionsId(0), &[]).unwrap();
        let first = s.take_calls().pop().unwrap().capability;
        s.settle_answer(first, Some(Value::Number(5.))).unwrap();
        s.core.limits().outcome_records = s.core.outcomes().len() + available;
        let result = s.run_due();
        let error = match result {
            Ok(_) => 0,
            Err(ActionError::Core(CoreVerdict::ResourceExhausted)) => 1,
            other => panic!("{other:?}"),
        };
        let armed = matches!(s.due(), Some((_,crate::Due::Then(0))));
        println!("VECTOR step 0 {error} {}", u32::from(armed));
        if armed {
            s.core.limits().outcome_records = usize::MAX;
            s.run_due().unwrap();
        }
        assert_eq!(s.due(), Some((0., crate::Due::Queue(0))));
    }
    let mut seed = 4901_u32;
    for (start, index) in [(0,0), (1,1), (0,2), (50,0), (1,2147483646)].into_iter()
        .chain((0..16).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 16, seed & 65535)
        })) {
        for flag in [false, true] {
            let cell = data::mutation_cell(start as usize, index as usize, flag);
            println!("VECTOR cell {start} {index} {} {cell}", u32::from(flag));
        }
    }
}

#[test]
fn cp_data_vectors_cutoffs() {
    let p = contract::compile(QUEUE).unwrap();
    for seed in 0..16 {
        let mut s = boot(&p);
        let count = 2 + seed % 4;
        for _ in 0..count { s.action(ActionsId(0), &[]).unwrap(); }
        let first = s.take_calls().pop().unwrap().capability;
        let available = if seed < 12 { seed % 3 } else { 3 };
        s.core.limits().outcome_records = s.core.outcomes().len() + available;
        let result = s.deliver_at(first, Some(Value::Number(5.)), Some(35.));
        let (status, refused, writes) = match result {
            Ok(receipt) => (u32::from(receipt.answer_committed),
                match receipt.refused { None => 0, Some((Some(_),_)) => 1, Some((None,_)) => 2 },
                receipt.writes.iter().map(|x| x.0.to_string()).collect::<Vec<_>>().join(",")),
            Err(ActionError::Core(CoreVerdict::ResourceExhausted)) => (0,0,String::new()),
            other => panic!("{other:?}"),
        };
        let due = match s.due() {
            Some((_, crate::Due::Then(_))) => 1,
            Some((_, crate::Due::Queue(_))) => 2,
            None => 0,
            other => panic!("{other:?}"),
        };
        println!("VECTOR cutoff {count} {available} {status} {refused} {due} {} {} {}",
            s.queued(0), s.now(), if writes.is_empty() { "-" } else { &writes });
    }
}
