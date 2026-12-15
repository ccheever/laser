#![allow(unused_mut)]
include!(concat!(env!("S"), "/source_observed.rs"));
use super::{decode_structure, encode, ObservedPage, ObservedSchema};
struct Plan {
    inner: RustPlan,
    spec: Vec<u8>,
}
impl Plan {
    fn new(c: &Collection) -> Result<Self, PlanRefusal> {
        Self::build(c, None)
    }
    fn with_served_position(c: &Collection, n: u32) -> Result<Self, PlanRefusal> {
        Self::build(c, Some(n))
    }
    fn build(c: &Collection, n: Option<u32>) -> Result<Self, PlanRefusal> {
        use PlanRefusal::*;
        let d = Descriptor {
            sources: &[],
            collections: std::slice::from_ref(c),
        };
        let mut spec = super::spec(&d);
        spec.extend(super::words(&[n.is_some() as u32, n.unwrap_or(0)]));
        let result = if let Some(n) = n {
            RustPlan::with_served_position(c, n)
        } else {
            RustPlan::new(c)
        };
        let (error, field) = match &result {
            Ok(_) => (0, 0),
            Err(Bytes(x)) => (201, *x),
            Err(EmptyPrimary) => (202, 0),
            Err(MissingProjection(x)) => (203, *x),
            Err(NullableProjection(x)) => (204, *x),
            Err(InvalidPrefix) => (205, 0),
            Err(ProjectionTooWide(x)) => (206, *x),
        };
        super::emit(31, &spec, error, &field.to_le_bytes());
        result.map(|inner| Self { inner, spec })
    }
    fn convert<'a>(&self, v: impl Snapshot<'a>) -> Result<Vec<Row>, Refusal> {
        let result = self.inner.convert(v);
        // Keep instrumentation out of the reference test's allocation meter.
        let prior = METER.replace(None);
        {
            let mut input = self.spec.clone();
            v.save(&mut input);
            if let Some((rows, fields)) = v.visited() {
                let mut answer = super::words(&[rows, fields]);
                match &result {
                    Ok(values) => {
                        answer.extend(super::wire(values));
                        super::emit(61, &input, 0, &answer)
                    }
                    Err(e) => {
                        answer.extend(super::words(&[
                            e.row.map_or(u32::MAX, |x| x as u32),
                            e.field.unwrap_or(u32::MAX),
                        ]));
                        super::emit(61, &input, 211 + e.kind as u32, &answer)
                    }
                }
            }
            match &result {
                Ok(rows) => super::emit(32, &input, 0, &super::wire(rows)),
                Err(r) => super::emit(
                    32,
                    &input,
                    211 + r.kind as u32,
                    &super::words(&[
                        r.row.map_or(u32::MAX, |x| x as u32),
                        r.field.unwrap_or(u32::MAX),
                    ]),
                ),
            }
        }
        METER.set(prior);
        result
    }
}
trait Snapshot<'a>: View<'a> {
    fn save(self, b: &mut Vec<u8>);
    fn visited(self) -> Option<(u32, u32)> {
        None
    }
}
impl<'a> Snapshot<'a> for Borrowed<'a> {
    fn save(self, b: &mut Vec<u8>) {
        self.0.save(b)
    }
}
impl<'a> Snapshot<'a> for Counted<'a> {
    fn visited(self) -> Option<(u32, u32)> {
        if let Self::List(_, v) = self {
            Some((v.rows.get() as u32, v.fields.get() as u32))
        } else {
            None
        }
    }
    fn save(self, b: &mut Vec<u8>) {
        if let Self::List(rows, _) = self {
            b.push(1);
            b.extend(super::words(&[u32::try_from(rows.len()).unwrap()]));
            for r in rows {
                r.save(b)
            }
        } else {
            unreachable!()
        }
    }
}
impl Input {
    fn save(&self, b: &mut Vec<u8>) {
        match self {
            Self::List(v) | Self::Record(v) => {
                b.push(if matches!(self, Self::List(_)) { 1 } else { 2 });
                b.extend(super::words(&[u32::try_from(v.len()).unwrap()]));
                for item in v {
                    item.save(b)
                }
            }
            Self::Option(None) => b.push(3),
            Self::Option(Some(v)) => {
                b.push(4);
                v.save(b)
            }
            Self::Text(s) => {
                b.push(5);
                b.extend(super::words(&[u32::try_from(s.len()).unwrap()]));
                b.extend(s.as_bytes());
            }
            Self::Boolean(x) => b.push(6 + *x as u8),
        }
    }
}
pub fn numbers() {
    let mut random = 0x9e3779b97f4a7c15u64;
    let mut number = |t: Scalar, s: &str| {
        let mut raw = vec![t as u8 + 1];
        raw.extend(s.as_bytes());
        match convert_one(t, s) {
            Ok(v) => {
                let x = match v {
                    Value::Unsigned(x) => x,
                    Value::Signed(x) => x as u64,
                    Value::Number(x) => x.to_bits(),
                    _ => unreachable!(),
                };
                super::emit(4, &raw, 0, &x.to_le_bytes())
            }
            Err(_) => super::emit(4, &raw, 2, &[]),
        }
    };
    for _ in 0..40 {
        let n = super::next(&mut random);
        let x = super::next(&mut random) % 700;
        for t in [Scalar::Unsigned, Scalar::Signed, Scalar::Number] {
            number(t, &format!("{n}e{}", x as i32 - 360))
        }
    }
}

pub fn pause(call: impl FnOnce()) {
    let prior = METER.replace(None);
    call();
    METER.set(prior);
}
