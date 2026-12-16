use exact_data_seam::{
    Answer, CacheMode, DataError, DataSource, FailureKind, HttpScheduling, LongPoll, Outcome,
    Overlaid, Redirect, Request, Response, Socket, SocketCall, SocketOp, Store, SurfaceOutcome,
    SurfaceRequest, Target, Write,
};
use exact_plan::{bytes::Reader, Plan, Value};
use std::cell::{OnceCell, RefCell};
mod k {
    include!(env!("LABI_BINDINGS"));
}
#[allow(dead_code, unused_imports)]
mod state {
    include!(env!("LABI_OWNER"));
}
pub mod draw;
mod exports;
mod fields;
mod projection;
use fields::Fields;
use projection::{decode, encode, simple};
#[doc(hidden)]
pub fn export_guard(op: u32, s: u64, p: u64, n: u32) -> u32 {
    k::labi_export(op, s, p, n).unwrap()
}
pub const ABI: u32 = 12;
pub const MAX_MESSAGE: usize = exact_data_seam::MAX_HOST_WORK_BYTES;

fn error(e: impl std::fmt::Debug) -> String {
    format!("logic ABI: {e:?}")
}
pub fn metadata_request() -> Vec<u8> {
    simple(0, &[]).unwrap()
}
pub fn bind_request(plan: &[u8]) -> Result<Vec<u8>, String> {
    simple(1, plan)
}
pub fn activate_request() -> Vec<u8> {
    simple(2, &[]).unwrap()
}
pub fn call_request(
    target: Option<Target>,
    store: &Store,
    source: &str,
    args: &[Value],
    outcome: Option<&Outcome>,
) -> Result<Vec<u8>, String> {
    encode(0, Fields::call(target, store, source, args, outcome))
}
pub fn overlay_request(
    source: &str,
    args: &[Value],
    answer: &Value,
    writes: &[Write<'_>],
) -> Result<Vec<u8>, String> {
    encode(9, Fields::overlay(source, args, answer, writes))
}
pub fn overlay_reply(data: &[u8]) -> Result<Option<Overlaid>, DataError> {
    let mut v = decode(5, data, Fields::default(), None).map_err(DataError::Interface)?;
    match v.word() {
        0 => Ok(None),
        1 => Ok(Some(Overlaid {
            value: v.value(),
            keep: (0..v.word()).map(|_| v.word()).collect(),
        })),
        2 => Err(DataError::Unavailable(v.string())),
        3 => Err(DataError::UnknownSource(v.string())),
        _ => unreachable!(),
    }
}
pub fn metadata_reply(data: &[u8]) -> Result<(String, String), String> {
    let mut v = decode(2, data, Fields::default(), None)?;
    Ok((v.string(), v.string()))
}
pub fn unit_reply(data: &[u8]) -> Result<(), String> {
    decode(3, data, Fields::default(), None).map(drop)
}
pub fn call_reply(data: &[u8], store: &mut Store) -> Result<Answer, DataError> {
    let mut v = decode(4, data, Fields::keys(store), None).map_err(DataError::Unavailable)?;
    v.effects(store)?;
    v.answer()
}

fn owner() -> state::host::Session {
    let mut state = state::host::Session::new(1).unwrap();
    state.create(0).unwrap();
    state
}
pub struct Session<D> {
    data: D,
    state: RefCell<state::host::Session>,
    snapshot: OnceCell<Vec<u8>>,
}
impl<D: DataSource> Session<D> {
    pub fn new(data: D) -> Self {
        Self {
            data,
            state: RefCell::new(owner()),
            snapshot: OnceCell::new(),
        }
    }
    pub fn output(&self) -> &[u8] {
        self.snapshot.get_or_init(|| {
            let mut k = self.state.borrow_mut();
            let size = k.copy(0, &mut []).unwrap();
            let mut data = vec![0; size as usize];
            assert_eq!(k.copy(0, &mut data).unwrap(), size);
            data
        })
    }
    fn publish(&mut self, mode: u32, a: Fields) -> Result<(), String> {
        let candidate = encode(mode, a)?;
        if !self.state.get_mut().publish(0, &candidate).map_err(error)? {
            return Err("logic ABI output allocation failed".into());
        }
        self.snapshot.take();
        Ok(())
    }
    pub fn dispatch(&mut self, input: &[u8]) -> Result<(), String> {
        let mut v = projection::request(input, &self.data)?;
        let op = v.word();
        let mut a = Fields::default();
        match op {
            0 => {
                a.bytes(self.data.app_id());
                a.bytes(self.data.grants());
                self.publish(2, a)
            }
            1 | 2 => {
                let r = if op == 1 {
                    let plan = Plan::decode(v.bytes()).map_err(error)?;
                    self.data.bind(&plan);
                    Ok(())
                } else {
                    self.data.activate()
                };
                if let Err(e) = r {
                    a.answer(&Err(e))
                }
                self.publish(3, a)
            }
            3 | 4 | 6 | 7 => {
                let source = v.text();
                let Value::List(args) = v.args() else {
                    unreachable!()
                };
                let target = match v.word() {
                    0 => None,
                    1 => Some(Target::Resource(v.word() as usize)),
                    2 => Some(Target::Mutation(v.word() as usize)),
                    3 => Some(Target::Sent(v.word() as usize, v.word())),
                    _ => unreachable!(),
                };
                let scope = v.scope();
                let snapshot = (0..v.word())
                    .map(|_| (v.string(), v.bytes().into()))
                    .collect();
                let mut store = Store::module_mirror(self.data.grants(), snapshot);
                let outcome = matches!(op, 4 | 7).then(|| v.outcome());
                v.turn(&mut store);
                let answer = store.with_grants(&scope, |s| match op {
                    3 => self.data.answer(s, source, &args),
                    6 => self.data.answer_for(target.unwrap(), s, source, &args),
                    4 => self.data.parse(s, source, &args, outcome.unwrap()),
                    7 => self
                        .data
                        .parse_for(target.unwrap(), s, source, &args, outcome.unwrap()),
                    _ => unreachable!(),
                });
                self.publish(4, Fields::effects(&mut store, &answer))
            }
            5 => {
                let source = v.text();
                let Value::List(args) = v.args() else {
                    unreachable!()
                };
                let answer = v.value();
                let backing: Vec<_> = (0..v.word())
                    .map(|_| {
                        let (id, mutation, source, args, reply, answered) =
                            (v.word(), v.text(), v.text(), v.args(), v.word(), v.flag());
                        let reply =
                            (reply != u64::MAX).then(|| Value::from_bytes(v.span(reply)).unwrap());
                        (id, mutation, source, args, reply, answered)
                    })
                    .collect();
                let writes = backing
                    .iter()
                    .map(|(id, mutation, source, args, reply, answered)| {
                        let Value::List(args) = args else {
                            unreachable!()
                        };
                        Write {
                            id: *id,
                            mutation,
                            source,
                            args,
                            reply: reply.as_ref(),
                            answered: *answered,
                        }
                    })
                    .collect::<Vec<_>>();
                let result = self.data.overlay(source, &args, &answer, &writes);
                self.publish(5, Fields::overlaid(result))
            }
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
use exact_plan::bytes::Writer;
#[cfg(test)]
mod private;
#[cfg(test)]
use private::*;
#[cfg(test)]
mod socket_tests;
#[cfg(test)]
mod tests;
