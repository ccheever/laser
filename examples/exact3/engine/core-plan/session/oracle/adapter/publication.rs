// At most one immutable type projection per settlement. No projection
// is retained across plan replacement or allocated for an empty turn.
#[derive(Default)]
pub(super) struct TypeCheck(core::cell::OnceCell<ParamSchema>, pub(super) core::cell::Cell<u32>);

impl TypeCheck {
    pub(super) fn check(&self, p: &super::Plan, kind: u32, ty: exact_plan::TypesId, v: &super::Value) -> u32 {
        let table = self.0.get_or_init(|| ParamSchema::new(p));
        if let Some((status, visits)) = number_pages(table, kind, &[], ty.0, v) {
            if kind == 3 { self.1.set(visits); }
            if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K candidate {kind} {} {status}", ty.0);
            }
            return status;
        }
        let mut stack = [0; 192];
        let mut extra = Vec::new();
        loop {
            let frames = if extra.is_empty() { &mut stack[..] } else { &mut extra[..] };
            let status = native::ffi::cp_session_candidate(
                kind, ty.0, &table.rows, &table.fields, &table.names, &mut live_bytes(v), frames,
            ).unwrap();
            if status != u32::MAX - 7 {
                assert!(matches!((kind, status), (1, 0..=3) | (2, 0..=2) | (3, 0 | 4)));
                if kind == 3 { self.1.set(frames[0]); }
                if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                    std::eprintln!("K candidate {kind} {} {status}", ty.0);
                }
                return status;
            }
            let size = frames.len()*2;
            extra.resize(size, 0);
        }
    }
}

pub(super) fn fold(
    mut writes: Vec<(super::SlotsId, super::Value)>,
    router: Option<super::SlotsId>,
) -> (Vec<(super::SlotsId, super::Value)>, Option<usize>) {
    let ids = writes.iter().map(|(slot, _)| slot.0).collect::<Vec<_>>();
    let mut order = vec![0; writes.len()];
    let key = router.map_or(0, |id| id.0 as u64 + 1);
    let status = native::ffi::cp_session_fold(&ids, key, &mut order).unwrap();
    assert_ne!(status, u64::MAX);
    order.truncate(status as u32 as usize);
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K fold {key} {ids:?} {status} {order:?}");
    }
    let slots = order.into_iter().map(|i| {
        let (id, value) = &mut writes[i as usize];
        (*id, core::mem::take(value))
    }).collect();
    (slots, (status >> 32).checked_sub(1).map(|pos| pos as usize))
}

include!("declarations.rs");
include!("body_bridge.rs");

fn demand_rows(rows: Vec<(usize, super::Demand)>) -> Vec<u64> {
    use super::Demand::*;
    if rows.is_empty() { return Default::default(); }
    let table = [Observe, More, Retry, MoreOrRetry, Refresh];
    let (keys, tags): (Vec<_>, Vec<_>) = rows.iter().map(|(id, demand)| {
        (*id as u64, table.iter().position(|v| v == demand).unwrap() as u8)
    }).unzip();
    let mut order = vec![0; keys.len()];
    let mut out = vec![0; 2 * keys.len()];
    let n = native::ffi::cp_demand_map(&keys, &tags, &mut order, &mut out).unwrap() as usize;
    assert!(n <= keys.len());
    out.truncate(2 * n);
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K demands {keys:?} {tags:?} {out:?}");
    }
    out
}

pub(super) fn alias_sources(id: u32, deriving: u32, kind: u32, linked: bool) -> u32 {
    let flags = native::ffi::cp_session_alias(id, deriving, kind, linked).unwrap();
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K alias {id} {deriving} {kind} {} {flags}", linked as u32);
    }
    flags
}

include!("written.rs");

pub(super) fn journal_write<'a>(slot: usize, slots: usize, old: impl FnOnce() -> &'a super::Value, next: &super::Value) -> Option<bool> {
    let result = written(slot,slots,old,next);
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K written {slot} {slots} {}", result.map_or(4, u8::from));
    }
    result
}

mod route_wire {
    use exact_core_eval::routes as exact_route;
    include!("wire.rs");
}

pub(super) fn window_url(
    plan: &super::Plan, routes: Option<&exact_core_eval::routes::Routes>,
    name: &str, args: &mut [super::Value],
) -> Result<(), ()> {
    let arg = args.first().and_then(super::Value::as_str);
    match native::ffi::cp_session_open(name.as_bytes(),routes.is_some(),arg.is_some(),false,false,false).unwrap() {
        0 => return Ok(()),
        2 => return Err(()),
        1 => (),
        code => panic!("window dispatch {code}"),
    }
    let raw = arg.unwrap();
    let plan = route_wire::Wire::plan(plan).and_then(|p| p.current(&routes.unwrap().table)).map_err(|_| ())?;
    let size = plan.0.len() + 4096 + raw.len() * 16;
    route_wire::width(size).map_err(|_| ())?;
    let mut arena = vec![0;size];
    loop {
        let handle = native::ffi::cp_session_url(&plan.0,raw.as_bytes(),&mut arena).unwrap();
        if handle == u32::MAX {
            route_wire::width(arena.len()*2).map_err(|_| ())?;
            arena.resize(arena.len()*2,0);
            continue;
        }
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K window url {raw:?} {}", u8::from(handle!=0));
        }
        if handle == 0 { return Err(()); }
        let start=handle as usize;
        let bytes: Vec<_> = arena[start+1..start+1+arena[start] as usize].iter().map(|&v|v as u8).collect();
        args[0] = super::Value::str(core::str::from_utf8(&bytes).unwrap());
        return Ok(());
    }
}

pub(super) fn retain_window(name:&str, reset:bool, guards:bool) -> bool {
    native::ffi::cp_session_open(name.as_bytes(),false,false,true,reset,guards).unwrap()!=3
}

include!("answer_pages.rs");

pub(super) fn answer_order(
    select: u32, plan: &super::Plan, owed: &[(crate::WorkTarget,u64,exact_core_data::Failure)],
    live: Option<crate::WorkTarget>,
) -> Vec<u64> {
    use crate::WorkTarget;
    let targets:Vec<u64>=owed.iter().map(|row|&row.0).chain(live.as_ref()).map(|target| match *target {
        WorkTarget::Resource(i) => (1u64<<32) | u64::from(u32::try_from(i).unwrap()),
        WorkTarget::Member { family, .. } => (2u64<<32) | u64::from(u32::try_from(family).unwrap()),
        WorkTarget::Mutation { .. } => 0,
    }).collect();
    if targets.is_empty() { return Vec::new(); }
    let mut order=vec![0;targets.len()];
    let n=native::ffi::cp_session_answers(select,live.is_some(),&page_bytes(plan),&targets,&mut order).unwrap();
    assert!(n as usize<=targets.len());
    order.truncate(n as usize);
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
        std::eprintln!("K answer {} {:?} {:?}", live.is_some() as u8, targets,order);
    }
    order
}

// The graph API writes woken reader ids into a BTreeSet. Drain each
// callback's loan into the session owner before choosing another id.
pub(super) struct Agenda(Port);

impl Agenda {
    fn request(port:&Port, op:u32, input:u64, ids:&[u64]) -> Result<u64,super::CoreFault> {
        let mut msg=[0u64;10];
        msg[0]=input;
        let status=port.0.borrow_mut().send(0,op,&[],ids,&mut msg).unwrap();
        if std::env::var_os("CP_TRACE_NUMBERS").is_some() {
            std::eprintln!("K agenda {op} {input} {ids:?} {status} {}",msg[0]);
        }
        match status {
            0=>Ok(msg[0]),
            6=>Err(super::CoreFault::AllocationRefused),
            _=>Err(super::CoreFault::InvalidPlan),
        }
    }

    pub(super) fn begin(port:&Port,n:usize) -> Result<Self,super::CoreFault> {
        Self::request(port,103,n as u64,&[])?;
        Ok(Self(port.clone()))
    }
    pub(super) fn next(&self,woken:&mut super::BTreeSet<usize>) -> Result<Option<usize>,super::CoreFault> {
        let mut ids=[0u64;64];
        let mut n=0;
        for id in core::mem::take(woken) {
            ids[n]=id as u64;
            n+=1;
            if n==ids.len() {
                Self::request(&self.0,104,0,&ids)?;
                n=0;
            }
        }
        if n>0 { Self::request(&self.0,104,0,&ids[..n])?; }
        let id=Self::request(&self.0,105,0,&[])?;
        Ok((id!=u64::MAX).then_some(id as usize))
    }
    pub(super) fn defer(&self,id:usize) -> Result<(),super::CoreFault> {
        Self::request(&self.0,106,0,&[id as u64]).map(drop)
    }
    pub(super) fn resume(&self) -> Result<(),super::CoreFault> {
        Self::request(&self.0,107,0,&[]).map(drop)
    }
}

impl Drop for Agenda {
    fn drop(&mut self) {
        Self::request(&self.0,108,0,&[]).expect("close pending binding set");
    }
}

pub(super) fn region_changes(input:impl ExactSizeIterator<Item=usize>,tick:bool,clock:usize,
    reads:Option<&super::BTreeSet<usize>>
) -> Result<(super::BTreeSet<usize>,bool),super::CoreFault> {
    let mut keys=Vec::new();
    keys.try_reserve_exact(input.len()+1).map_err(|_|super::CoreFault::AllocationRefused)?;
    keys.extend(input.map(|v| v as u64));
    let raw=std::env::var_os("CP_TRACE_NUMBERS").map(|_| keys.clone());
    keys.push(0);
    let len=native::ffi::cp_session_changes(&mut keys,tick,clock as u64).unwrap();
    if len==u32::MAX {return Err(super::CoreFault::InvalidPlan);}
    keys.truncate(len as usize);
    let mut at=0u32;
    if let Some(reads)=reads {
        let mut page=[0u64;32];
        while at<len {
            let from=keys[at as usize] as usize;
            let mut size=0;
            for id in reads.range(from..).take(page.len()) {
                page[size]=*id as u64;
                size+=1;
            }
            let next=native::ffi::cp_session_probe(&keys,at,&page[..size]).unwrap();
            assert!(next>at);
            at=next;
        }
    }
    let hit=at==u32::MAX;
    if let Some(mut raw)=raw {
        if tick { raw.push(clock as u64); }
        let ids=reads.map(|set|set.iter().copied().collect::<Vec<_>>()).unwrap_or_default();
        std::eprintln!("K region change {raw:?} {keys:?} {ids:?} {}",hit as u8);
    }
    Ok((keys.into_iter().map(|k|k as usize).collect(),hit))
}

// Project the core's chosen variant and the exact UTF-8 bytes copied
// by that provider. A slot trap carries typedness in place of a code.
pub(super) fn boundary(
    status: u32, action: Option<&str>, name: &str, typed: Option<bool>,
) -> super::ActionError {
    use super::ActionError;
    let mut dst = vec![0; name.len() + action.unwrap_or_default().len()];
    let result = if let Some(typed) = typed {
        native::ffi::cp_session_slot_fault(typed, name.as_bytes(), &mut dst)
    } else {
        native::ffi::cp_session_fault(
            status, action.is_some(), action.unwrap_or_default().as_bytes(), name.as_bytes(), &mut dst,
        )
    }.unwrap();
    let split = (result >> 32) as usize;
    dst.truncate(split + name.len());
    let mut action = String::from_utf8(dst).unwrap();
    let name = action.split_off(split);
    match result as u32 {
        3 => ActionError::Core(super::CoreVerdict::ResourceExhausted),
        5 => ActionError::ArgumentType { action, param: name },
        6 => ActionError::NonFiniteValue { name },
        8 => ActionError::SlotType { slot: name },
        9 => ActionError::StringTooLong { name },
        tag => panic!("action fault {tag}"),
    }
}

// No target or typed payload outlives the borrowed turn. A terminal
// reply is either the requested destination or the exact refusal.
pub(super) struct ReplyDoor([u32; 4]);

impl ReplyDoor {
    pub(super) fn new(selection: u32, data: bool, offer: u32) -> Result<Self, super::ActionError> {
        let mut cursor = Self([0; 4]);
        let request = native::ffi::cp_session_door(selection, data, offer, &mut cursor.0).unwrap();
        cursor.accept(request)?;
        Ok(cursor)
    }

    pub(super) fn step(&self) -> u32 { self.0[0] }
    pub(super) fn account(&self) -> bool { self.0[3] != 0 }

    pub(super) fn answer(&mut self, answer: u32, source: &[u8]) -> Result<(), super::ActionError> {
        let op = self.step();
        #[cfg(test)]
        if op == 4 && std::env::var("CP_DOOR_FAULT").as_deref() == Ok("skip") {
            return Err(super::ActionError::MissingRouter);
        }
        let request = native::ffi::cp_session_door_reply(op, answer, source, &mut self.0).unwrap();
        #[cfg(test)]
        if op == 4 && std::env::var("CP_DOOR_FAULT").as_deref() == Ok("reply") {
            self.0[0] = 13;
            return self.accept(13);
        }
        self.accept(request)
    }

    fn accept(&self, request: u32) -> Result<(), super::ActionError> {
        use super::{ActionError, CoreVerdict};
        use exact_core::door::DoorVerdict;
        assert_eq!(request, self.step());
        match request {
            1..=6 | 14..=17 => Ok(()),
            10 => Err(ActionError::MissingRouter),
            11 => Err(ActionError::Core(CoreVerdict::Door(DoorVerdict::InvalidIdentity))),
            12 => Err(ActionError::Core(CoreVerdict::Door(DoorVerdict::WrongClass))),
            13 => Err(ActionError::Core(CoreVerdict::ResourceExhausted)),
            other => panic!("invalid reply cursor {other}"),
        }
    }
}

pub(super) fn mutation_refresh(
    demands: &mut alloc::collections::BTreeMap<usize, super::Demand>,
    refresh: &[usize],
) -> Result<(), exact_core::CoreFault> {
    use super::Demand::*;
    if refresh.is_empty() { return Ok(()); }
    let table = [Observe, More, Retry, MoreOrRetry, Refresh];
    let (mut keys, mut tags): (Vec<_>, Vec<_>) = demands.iter().map(|(key, value)| {
        (*key as u64, table.iter().position(|v| v == value).unwrap() as u8)
    }).unzip();
    let prior = keys.len();
    keys.extend(refresh.iter().map(|&id| id as u64));
    tags.resize(keys.len(), 0);
    let mut order = vec![0; keys.len()];
    let mut dst = vec![0; 2 * keys.len()];
    let len = native::ffi::cp_session_mutation_demands(
        prior as u32, &keys, &mut tags, &mut order, &mut dst,
    ).unwrap();
    if len == u32::MAX { return Err(exact_core::CoreFault::ResourceExhausted); }
    *demands = dst[..2 * len as usize].chunks_exact(2)
        .map(|pair| (pair[0] as usize, table[pair[1] as usize])).collect();
    Ok(())
}
