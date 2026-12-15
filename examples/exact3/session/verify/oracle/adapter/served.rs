use crate::{verify, Options, Refusal, Seed, BUDGET, DEPTH};
use exact_diag::{ids, Applicability, Diagnostic, Fix, Id};
use exact_session::api::OpenVerdict;
use serde_json::Value;
use std::path::Path;
include!("seed_name.rs");

// Lend private Receipt fields to K through the dependency's event API.
// There are no JSON bytes on this boundary. Values are the caller's
// actual OpenVerdict.result slots. Unsupported field kinds fail closed.
mod fields {
    use super::Value;
    use serde::ser::{self, Impossible, Serialize};
    type Error = serde_json::Error;
    type Result<T> = std::result::Result<T, Error>;
    fn invalid() -> Error {
        ser::Error::custom("unexpected receipt field")
    }
    #[derive(Default)]
    struct Slots {
        stack: Vec<Value>,
        frames: [u32; 24],
        keys: Vec<String>,
    }
    impl Slots {
        fn send(&mut self, tag: u32, value: Value) -> Result<()> {
            let op = vfy::vfy_wire(&mut self.frames, tag).unwrap();
            let field = if tag == 3 {
                self.stack.pop().ok_or_else(invalid)?
            } else {
                value
            };
            match op {
                1 => self.stack.push(Value::Array(Vec::new())),
                2 => self.stack.push(Value::Object(Default::default())),
                3 => self.stack.push(field),
                4 => self
                    .stack
                    .last_mut()
                    .and_then(Value::as_array_mut)
                    .ok_or_else(invalid)?
                    .push(field),
                5 => self.keys.push(field.as_str().ok_or_else(invalid)?.into()),
                6 => {
                    self.stack
                        .last_mut()
                        .and_then(Value::as_object_mut)
                        .ok_or_else(invalid)?
                        .insert(self.keys.pop().ok_or_else(invalid)?, field);
                }
                _ => return Err(invalid()),
            }
            Ok(())
        }
    }
    pub fn receipt(receipt: &crate::api::Receipt) -> Value {
        let mut slots = Slots::default();
        match receipt.serialize(&mut slots) {
            Ok(()) => slots.stack.pop().unwrap_or_default(),
            Err(_) => Value::Null,
        }
    }
    macro_rules! unsupported {
        ($($name:ident($ty:ty)),*)=>{$(fn $name(self,_:$ty)->Result<()>{Err(invalid())})*};
    }
    impl<'a> ser::Serializer for &'a mut Slots {
        type Ok = ();
        type Error = Error;
        type SerializeSeq = Self;
        type SerializeMap = Self;
        type SerializeStruct = Self;
        type SerializeTuple = Impossible<(), Error>;
        type SerializeTupleStruct = Impossible<(), Error>;
        type SerializeTupleVariant = Impossible<(), Error>;
        type SerializeStructVariant = Impossible<(), Error>;
        fn serialize_u32(self, x: u32) -> Result<()> {
            self.serialize_u64(x.into())
        }
        fn serialize_u64(self, x: u64) -> Result<()> {
            self.send(5, x.into())
        }
        fn serialize_str(self, x: &str) -> Result<()> {
            self.send(4, x.into())
        }
        fn serialize_unit_variant(self, _: &'static str, _: u32, v: &'static str) -> Result<()> {
            self.serialize_str(v)
        }
        fn serialize_some<T: Serialize + ?Sized>(self, x: &T) -> Result<()> {
            x.serialize(self)
        }
        fn serialize_seq(self, _: Option<usize>) -> Result<Self> {
            self.send(1, Value::Null)?;
            Ok(self)
        }
        fn serialize_map(self, _: Option<usize>) -> Result<Self> {
            self.send(2, Value::Null)?;
            Ok(self)
        }
        fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self> {
            self.serialize_map(None)
        }
        unsupported!(
            serialize_bool(bool),
            serialize_i8(i8),
            serialize_i16(i16),
            serialize_i32(i32),
            serialize_i64(i64),
            serialize_u8(u8),
            serialize_u16(u16),
            serialize_f32(f32),
            serialize_f64(f64),
            serialize_char(char),
            serialize_bytes(&[u8]),
            serialize_unit_struct(&'static str)
        );
        fn serialize_none(self) -> Result<()> {
            Err(invalid())
        }
        fn serialize_unit(self) -> Result<()> {
            Err(invalid())
        }
        fn serialize_newtype_struct<T: Serialize + ?Sized>(
            self,
            _: &'static str,
            _: &T,
        ) -> Result<()> {
            Err(invalid())
        }
        fn serialize_newtype_variant<T: Serialize + ?Sized>(
            self,
            _: &'static str,
            _: u32,
            _: &'static str,
            _: &T,
        ) -> Result<()> {
            Err(invalid())
        }
        fn serialize_tuple(self, _: usize) -> Result<Self::SerializeTuple> {
            Err(invalid())
        }
        fn serialize_tuple_struct(
            self,
            _: &'static str,
            _: usize,
        ) -> Result<Self::SerializeTupleStruct> {
            Err(invalid())
        }
        fn serialize_tuple_variant(
            self,
            _: &'static str,
            _: u32,
            _: &'static str,
            _: usize,
        ) -> Result<Self::SerializeTupleVariant> {
            Err(invalid())
        }
        fn serialize_struct_variant(
            self,
            _: &'static str,
            _: u32,
            _: &'static str,
            _: usize,
        ) -> Result<Self::SerializeStructVariant> {
            Err(invalid())
        }
    }
    impl ser::SerializeSeq for &mut Slots {
        type Ok = ();
        type Error = Error;
        fn serialize_element<T: Serialize + ?Sized>(&mut self, x: &T) -> Result<()> {
            x.serialize(&mut **self)
        }
        fn end(self) -> Result<()> {
            self.send(3, Value::Null)
        }
    }
    impl ser::SerializeMap for &mut Slots {
        type Ok = ();
        type Error = Error;
        fn serialize_key<T: Serialize + ?Sized>(&mut self, x: &T) -> Result<()> {
            x.serialize(&mut **self)
        }
        fn serialize_value<T: Serialize + ?Sized>(&mut self, x: &T) -> Result<()> {
            x.serialize(&mut **self)
        }
        fn end(self) -> Result<()> {
            self.send(3, Value::Null)
        }
    }
    impl ser::SerializeStruct for &mut Slots {
        type Ok = ();
        type Error = Error;
        fn serialize_field<T: Serialize + ?Sized>(&mut self, k: &'static str, x: &T) -> Result<()> {
            self.send(4, k.into())?;
            x.serialize(&mut **self)
        }
        fn end(self) -> Result<()> {
            self.send(3, Value::Null)
        }
    }
}
fn act(op: u32, a: bool, b: bool, x: &str) -> u64 {
    vfy::vfy_serve(op, a, b, x.as_bytes(), 0, 0).unwrap()
}
fn text(op: u32, x: &str, y: &str, n: u64) -> String {
    let mut dst = vec![0; 128 + x.len() + y.len()];
    let size = vfy::vfy_serve_text(
        op,
        &[],
        x.as_bytes(),
        y.as_bytes(),
        &[],
        &[],
        n,
        0,
        &mut dst,
    )
    .unwrap();
    assert!(size > 0 && size <= dst.len() as u64);
    dst.truncate(size as usize);
    String::from_utf8(dst).unwrap()
}
fn msg(op: u32) -> String {
    text(op, "", "", 0)
}
fn join(a: String, b: String) -> String {
    text(19, &a, &b, 0)
}
fn explained(id: Id, message: String) -> Diagnostic {
    let fix = Fix::command(
        text(1, id.name, "", 0),
        Applicability::None,
        [msg(2), msg(3), id.name.into()],
    );
    Diagnostic::new(id, message).fix(fix)
}
fn seed(name: &str) -> Option<Seed> {
    Some(match act(3, cfg!(debug_assertions), false, name) {
        0 => return None,
        1 => Seed::RestoresPanic,
        2 => Seed::RequestSkipsPresentation,
        3 => Seed::CallSkipsLaterCancelled,
        4 => Seed::RequestStopsAtFirstFailure,
        5 => Seed::RequestWrongFailureWord,
        6 => Seed::ResultRedirectsDuplicate,
        7 => Seed::TerminationOmitsRender,
        8 => Seed::TerminationDropsWarning,
        9 => Seed::SceneSkipsUnread,
        10 => Seed::TimerSkipsDeadline,
        11 => Seed::UrlUsesLive,
        _ => unreachable!(),
    })
}
pub fn served(
    app: &Path,
    depth: Option<u32>,
    states: Option<u64>,
    merge: Option<String>,
) -> OpenVerdict {
    if act(
        0,
        cfg!(panic = "abort"),
        std::env::var_os(crate::child::JOURNAL).is_some(),
        "",
    ) == 1
    {
        return crate::child::served(app, depth, states, merge)
            .unwrap_or_else(|why| receipt(Err(Refusal::Failed(why))));
    }
    let named = merge.as_deref().unwrap_or_default();
    use crate::api::Merge;
    let merge = match act(1, merge.is_some(), false, named) {
        1 => Merge::Key,
        2 => Merge::ExactState,
        3 => Merge::Path,
        4 => return receipt(Err(Refusal::Failed(text(4, named, "", 0)))),
        _ => unreachable!(),
    };
    let bound = |a: Option<u64>, default| {
        vfy::vfy_serve(4, a.is_some(), false, &[], a.unwrap_or_default(), default).unwrap()
    };
    let options = Options {
        depth: bound(depth.map(u64::from), DEPTH.into()) as u32,
        budget: bound(states, BUDGET),
        merge,
        strict_lowering: act(2, false, false, &std::env::var(msg(5)).unwrap_or_default()) == 1,
        seed: seed(&std::env::var(SEED).unwrap_or_default()),
        ..Options::default()
    };
    receipt(verify(app, &options, exact_session::built_carrier(), None))
}
pub fn receipt(made: Result<crate::api::Receipt, Refusal>) -> OpenVerdict {
    let refused = |d: Diagnostic| OpenVerdict {
        result: Value::Null,
        text: String::new(),
        findings: vec![d.lost(msg(6))],
    };
    let r = match (
        act(5, made.is_ok(), matches!(&made, Err(Refusal::NoApp(_))), ""),
        made,
    ) {
        (1, Ok(r)) => r,
        (2, Err(Refusal::NoApp(s))) => return refused(explained(ids::SESSION_NO_APP, s)),
        (3, Err(Refusal::Failed(s))) => {
            let fix = Fix::command(msg(9), Applicability::None, [msg(2), msg(7), msg(8)]);
            return refused(Diagnostic::new(ids::CLI_INTERNAL, text(10, &s, "", 0)).fix(fix));
        }
        _ => unreachable!(),
    };
    let result = fields::receipt(&r);
    let mut findings = vec![];
    let mut open = vec![];
    let incomplete = act(
        7,
        r.exit_ok(),
        r.coverage() == crate::api::CoverageOutcome::Incomplete,
        "",
    ) == 1;
    for i in 0.. {
        let which = vfy::vfy_serve(8, false, false, &[], i, 0).unwrap();
        if which == 0 {
            break;
        }
        for c in result[msg(10 + which as u32)]
            .as_array()
            .into_iter()
            .flatten()
        {
            let string = |i| c[msg(i)].as_str().unwrap_or_default();
            let fact = string(14);
            match act(6, false, false, string(13)) {
                1 => {
                    let counter = &c[msg(16)];
                    let path = counter[msg(17)]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .reduce(join)
                        .unwrap_or_default();
                    let at = text(20, &path, counter[msg(18)].as_str().unwrap_or_default(), 0);
                    findings.push(
                        explained(ids::VERIFY_FALSE, text(21, fact, string(15), 0))
                            .lost(msg(22))
                            .actual(at),
                    );
                }
                2 if incomplete => {
                    let ob = c[msg(23)].as_str();
                    let why = if act(9, ob.is_some(), false, "") == 1 {
                        ob.unwrap().to_owned()
                    } else {
                        msg(24)
                    };
                    open.push(text(25, fact, &why, 0));
                }
                _ => (),
            }
        }
    }
    if incomplete {
        findings.push(
            explained(ids::VERIFY_INCOMPLETE, text(26, "", "", open.len() as u64))
                .lost(msg(27))
                .actual(open.into_iter().reduce(join).unwrap_or_default()),
        )
    }
    OpenVerdict {
        text: r.to_string(),
        result,
        findings,
    }
}
