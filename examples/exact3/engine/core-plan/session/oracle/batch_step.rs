use exact_plan::{SlotsId,Value};

struct State { pending_direct_slots: Vec<(SlotsId,Value)> }
struct Session { state: Option<State> }
include!("original_batch_step.rs");

fn fields(v:&Value)->(u64,u64) {
    match v {
        Value::Number(x)=>(1,x.to_bits()),
        Value::Bool(x)=>(2,u64::from(*x)),
        Value::Unit=>(3,0),
        Value::Option(None)=>(4,0),
        _=>(5,v.to_bytes().len() as u64),
    }
}

pub(super) fn cases() {
    for seed in 0u32..1024 {
        let mounted=seed%11!=0;
        let mut s=Session{state:mounted.then(||State{pending_direct_slots:vec![]})};
        let mut writes=Vec::new();
        let mut input=Vec::new();
        let mut text=Vec::new();
        let mut x=seed;
        for i in 0..(seed%8) {
            x=x.wrapping_mul(1664525).wrapping_add(1013904223);
            let id=if i==0 && seed%9==0 {u32::MAX} else {(x>>16)%4};
            let value=match x%9 {
                0=>Value::Unit,
                1=>Value::NONE,
                2=>Value::Number(f64::from_bits(0xfff8_0000_0000_0000|u64::from(x))),
                3=>Value::Number(-0.),
                4=>Value::Bool(x&16!=0),
                5=>Value::str(""),
                6=>Value::str(&format!("🌍{i} longer slot name {x}")),
                7=>Value::some(Value::list(vec![Value::Number(x as f64),Value::NONE])),
                _=>Value::record(vec![Value::Bool(true),Value::str("short")]),
            };
            let (kind,bits)=fields(&value);
            input.extend([(kind<<32)|u64::from(id),bits]);
            if kind==5 {text.extend(value.to_bytes());}
            writes.push((SlotsId(id),value));
        }
        let mut out=vec![0];
        let mut hash=0u64;
        if let Some(state)=s.state.as_mut() {
            if seed&16!=0 {state.pending_direct_slots.push((SlotsId(2),Value::Unit));}
        }
        let mut shadow=Session{state:s.state.as_ref().map(|state|State{
            pending_direct_slots:state.pending_direct_slots.clone()
        })};
        s.set_slots_direct(&writes);
        for write in &writes {
            let before=shadow.state.as_ref().map_or(0,|t|t.pending_direct_slots.len());
            shadow.set_slots_direct(core::slice::from_ref(write));
            if let Some(state)=&shadow.state {
                let at=state.pending_direct_slots.iter().position(|(id,_)|*id==write.0).unwrap();
                out.push((at as u64)|(u64::from(at==before)<<32));
                out[0]+=1;
            }
        }
        if let Some(state)=s.state {
            for (id,v) in state.pending_direct_slots {
                let (kind,bits)=fields(&v);
                hash=hash.wrapping_mul(131)^((kind<<32)|u64::from(id.0));
                hash=hash.wrapping_mul(131)^bits;
                if kind==5 {
                    for b in v.to_bytes() {hash=hash.wrapping_mul(131)^u64::from(b);}
                }
            }
        }
        out.push(hash);
        super::record_bytes(&format!("batch_step_{}",seed/64),229,&text,&input,&[mounted as u64,(seed>>4&1).into()],0,&out);
    }
}
