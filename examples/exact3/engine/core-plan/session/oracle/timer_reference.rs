use exact_core_eval::Step;
use exact_plan::Value;
use super::record;

include!("stock_timers.rs");

fn key(value: &Option<TimerKey>) -> (u64, u64, &[u8]) {
    match value {
        None => (0, 0, &[]),
        Some(TimerKey::Str(s)) => (1, 0, s.as_bytes()),
        Some(TimerKey::Num(n)) => (2, *n, &[]),
        Some(TimerKey::Bool(b)) => (3, (*b).into(), &[]),
    }
}

fn words(slot: &TimerSlot) -> [u64;7] {
    let (tag, bits, _) = key(&slot.current_key);
    [slot.armed.into(), tag, bits, slot.next_ms.to_bits(), slot.frame_base.to_bits(),
     slot.frame_k, slot.rearmed_live.into()]
}

fn observe(trace: &str, slots: &[TimerSlot]) {
    for (i, slot) in slots.iter().enumerate() {
        let (_, _, bytes) = key(&slot.current_key);
        let mut reply = words(slot).to_vec();
        reply.push(bytes.len() as u64);
        for chunk in bytes.chunks(8) {
            let mut word = [0;8];
            word[..chunk.len()].copy_from_slice(chunk);
            reply.push(u64::from_le_bytes(word));
        }
        assert!(reply.len()<=10);
        record(trace, 131, "", &[], &[i as u64], 0, &reply);
    }
}

pub fn cases(plan: &exact_plan::Plan) {
    let trace="timer_updates";
    let _live=super::launch(trace,plan,0.,true).unwrap();
    let mut slots: Vec<_>=(0..5).map(|i| TimerSlot {
        gate:vec![], key:vec![], armed:i%2==0, current_key:None,
        next_ms:100.+f64::from(i), frame_base:0., frame_k:1, rearmed_live:i%2!=0
    }).collect();
    record(trace,129,"",&[],&[slots.len() as u64],0,&[]);
    for (i,slot) in slots.iter().enumerate() {
        record(trace,130,"",&words(slot),&[i as u64],0,&[]);
    }
    observe(trace,&slots);
    for pass in 0..32usize {
        record(trace,132,"",&[],&[],0,&[]);
        let mut pending=Vec::new();
        for index in 0..slots.len() {
            if pass & (1<<index) == 0 {continue;}
            let n=pass+index;
            let v=match n%8 {
                0=>Value::Number(-0.),
                1=>Value::Number(-4.75),
                2=>Value::Bool(true),
                3=>Value::Bool(false),
                4=>Value::str(""),
                5=>Value::str("12345678"),
                6=>Value::str("𐀀12345678"),
                _=>Value::str("abcdefghijklmnop"),
            };
            let u=TimerUpdate {
                index, armed:n%9!=0, key:if n%9==0 {None} else {TimerKey::from_value(&v)},
                next_ms:if n%9==0 {f64::INFINITY} else {n as f64+0.25},
                frame_base:pass as f64, frame_k:(n as u64)*13579,
            };
            let (tag,bits,text)=key(&u.key);
            let input=[u.armed.into(), tag, bits, u.next_ms.to_bits(), u.frame_base.to_bits(),u.frame_k,0];
            record(trace,133,std::str::from_utf8(text).unwrap(),&input,&[index as u64],0,&[]);
            pending.push(u);
        }
        record(trace,134,"",&[],&[],0,&[pending.len() as u64]);
        observe(trace,&slots);
        if pass%5==1 {
            drop(pending);
            record(trace,136,"",&[],&[],0,&[]);
        } else {
            let n=pending.len();
            apply(&mut slots,pending);
            record(trace,135,"",&[],&[n as u64],0,&[]);
        }
        observe(trace,&slots);
    }
}

use exact_core_plan::ActionError as TimerActionError;
include!("timer_wire.rs");
include!("timer_debug.rs");

pub fn faults() {
    use exact_core_eval::{QuestionSite as Q, ReadSite as R, Trap::*};
    let pc = usize::MAX;
    let mut errors = vec![
        Malformed{pc}, StackUnderflow{pc}, UnwrapNone{pc},
        WriteNotDeclared{pc,slot:u32::MAX}, BadParam{pc,index:u16::MAX},
        BadScope{pc,depth:3}, BadField{pc,index:38}, BadJump{pc,target:88},
        StringTooLong{pc}, CallDepth{pc}, ValueTooLarge{pc}, ValueTooDeep{pc},
        IterationLimit{pc}, RangeCount{pc,non_finite:true}, RangeCount{pc,non_finite:false},
        PathParameter{pc}, Arity{pc,expected:pc}, CallLimit{pc}, NonFiniteKey{pc:0}, NoResult,
        NonFiniteSourceArgument{pc:Some(pc),argument:pc}, NonFiniteSourceArgument{pc:None,argument:pc},
        Constraint("Ω\t\n\0\"😀"), SlotValue{slot:pc,typed:true}, SlotValue{slot:0,typed:false},
        MissingCapability{pc,capability:"draw.\\\u{301}\u{7f}"},
    ];
    for opcode in 0..=u8::MAX {
        if let Some(op) = exact_plan::Opcode::from_wire(opcode) {
            errors.push(TypeMismatch{pc,op});
        }
    }
    for site in [Q::Gate, Q::Argument(pc), Q::List, Q::Key, Q::PageKey, Q::Continuation] {
        for reader in [R::Derive(exact_plan::DerivesId(77)), R::Binding(exact_plan::BindingsId(19)),
                       R::Resource(pc), R::Region(u32::MAX)] {
            errors.push(Question{site,cause:Box::new(Reader{site:reader,cause:Box::new(NonFiniteKey{pc})})});
        }
    }
    for error in std::iter::once(TimerActionError::MissingRouter)
        .chain(errors.into_iter().map(TimerActionError::Trap)) {
        let (words,text) = timer_wire(&error);
        let expected = timer_debug(error);
        let key = [text, &expected].concat();
        assert!(key.len()<=255);
        record("timer_boot_fault", 150, &key, &words, &[text.len() as u64], 0, &[expected.len() as u64]);
    }
}
