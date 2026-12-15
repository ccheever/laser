// Appended to each instrumented test file by harvest.py. Every
// CollectionPlan encode and decode and every ordinary Plan decode the
// tests make is recorded with Rust's result in the account record layout
// (../../account/oracle/envelopes.py), then the Display text of an error.
// Ops: 7 collection decode (reader 0 flat, 1 decode, 2 served extended,
// 3 extended), 8 encode (input the plan, aux the declarations), 10
// ordinary decode (reader 0 decode, 1 terminal, 2 static, 3 snapshot).
mod capture {
    use exact_plan::bytes::Writer;
    use exact_plan::collection::{
        AccountPartition, Admission, CollectionPlan, Declaration, Error, Paging, Refusal,
        ServedPart, WriteSite, SERVED_PAGED_DIGEST,
    };
    use exact_plan::{Code, Plan, PlanError, Units};
    use std::cell::RefCell;
    use std::io::Write as _;

    include!(concat!(env!("CTEST_ORACLE"), "/record.rs"));

    thread_local! {
        static STATE: RefCell<(String, Out, Option<String>)> =
            RefCell::new((String::new(), Out { bytes: vec![], count: 0 }, None));
    }

    pub fn start(name: &str) {
        STATE.with(|s| s.borrow_mut().0 = name.to_string());
    }

    /// Write each record to path as it is made, for a test that may abort.
    pub fn eager(path: &str) {
        STATE.with(|s| s.borrow_mut().2 = Some(path.to_string()));
    }

    /// Write every record to path; the count goes to stdout.
    pub fn finish(path: &str) {
        STATE.with(|s| {
            let s = s.borrow();
            std::fs::File::create(path).unwrap().write_all(&s.1.bytes).unwrap();
            println!("{}", s.1.count);
        });
    }

    fn with(f: impl FnOnce(&str, &mut Out)) {
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            let (name, out, eager) = &mut *s;
            f(name, out);
            if let Some(path) = eager {
                std::fs::File::create(path).unwrap().write_all(&out.bytes).unwrap();
            }
        });
    }

    /// The error, its Display text and the label strings a nested plan
    /// error carries (its quoted Debug fields), which a K caller supplies.
    fn failed(out: &mut Out, e: &Error) {
        error(&mut out.bytes, e);
        put(&mut out.bytes, e.to_string().as_bytes());
        let nested = match e {
            Error::Format(e) | Error::Collection { reason: Refusal::Declaration(e), .. } => format!("{e:?}"),
            _ => String::new(),
        };
        let labels: Vec<&str> = nested.split('"').skip(1).step_by(2).collect();
        assert!(labels.len() <= 3, "{nested}");
        out.bytes.push(labels.len() as u8);
        for label in labels {
            put(&mut out.bytes, label.as_bytes());
        }
    }

    /// The declaration list: a u32 count, then each in the envelope block
    /// layout with u32 lengths and counts throughout, a served part behind
    /// a flag and always in its extended form.
    fn declarations(decls: &[Declaration]) -> Vec<u8> {
        let mut w = Writer::default();
        w.u32(decls.len() as u32);
        for decl in decls {
            let Declaration {
                name, shape, key, authority, order, region, pitch, pending, current, failure,
                sites, entities, served,
            } = decl;
            w.string(name);
            w.u32(shape.0);
            w.u32(key.0);
            w.u8(*authority);
            w.u8(order.len().try_into().unwrap());
            w.bytes(order);
            w.u32(region.0);
            w.f64(*pitch);
            for id in [pending, current, failure] {
                w.u32(id.0);
            }
            w.u32(sites.len().try_into().unwrap());
            for site in sites {
                let WriteSite {
                    action, statement_offset, operation, argument: Code { offset, len }, result, pending,
                } = site;
                w.u32(action.0);
                w.u32(*statement_offset);
                w.u8(*operation as u8);
                w.u32(*offset);
                w.u32(*len);
                w.u32(result.map_or(u32::MAX, |id| id.0));
                w.u32(pending.map_or(u32::MAX, |id| id.0));
            }
            w.u32(entities.len().try_into().unwrap());
            for entity in entities {
                w.string(entity);
            }
            match served {
                Some(ServedPart { source, second_key, field_pointers }) => {
                    w.u8(1);
                    w.u32(source.0);
                    w.u32(second_key.map_or(u32::MAX, |id| id.0));
                    w.u32(field_pointers.len().try_into().unwrap());
                    for p in field_pointers {
                        w.string(p);
                    }
                }
                None => w.u8(0),
            }
        }
        w.into_vec()
    }

    pub fn record_decode(reader: u8, b: &[u8], a: Admission, result: &Result<CollectionPlan, Error>) {
        let admission = ADMISSIONS.iter().position(|x| *x == a).unwrap() as u8;
        with(|name, out| {
            out.head(name, 7, reader, admission, b, b"");
            match result {
                Ok(plan) => opened(&mut out.bytes, plan, plan.account_partition(), plan.paging()),
                Err(e) => failed(out, e),
            }
        });
    }

    fn read(reader: u8, b: &[u8], a: Admission) -> Result<CollectionPlan, Error> {
        let result = READERS[reader as usize](b, a);
        record_decode(reader, b, a, &result);
        result
    }
    pub fn decode_flat(b: &[u8], a: Admission) -> Result<CollectionPlan, Error> { read(0, b, a) }
    pub fn decode(b: &[u8], a: Admission) -> Result<CollectionPlan, Error> { read(1, b, a) }
    pub fn decode_served_extended(b: &[u8], a: Admission) -> Result<CollectionPlan, Error> { read(2, b, a) }
    pub fn decode_extended(b: &[u8], a: Admission) -> Result<CollectionPlan, Error> { read(3, b, a) }

    pub fn encode(plan: &Plan, decls: &[Declaration]) -> Result<Vec<u8>, Error> {
        let result = CollectionPlan::encode(plan, decls);
        with(|name, out| {
            out.head(name, 8, 0, OPEN, &plan.encode(), &declarations(decls));
            match &result {
                Ok(bytes) => {
                    out.bytes.push(0);
                    put(&mut out.bytes, bytes);
                }
                Err(e) => failed(out, e),
            }
        });
        result
    }

    fn ordinary(reader: u8, b: &[u8], result: Result<Plan, PlanError>) -> Result<Plan, PlanError> {
        with(|name, out| {
            out.head(name, 10, reader, OPEN, b, b"");
            match &result {
                Ok(plan) => {
                    out.bytes.push(0);
                    put(&mut out.bytes, &plan.encode());
                }
                Err(e) => {
                    out.bytes.push(1);
                    plan_error(&mut out.bytes, e);
                }
            }
        });
        result
    }
    pub fn plan_decode(b: &[u8]) -> Result<Plan, PlanError> { ordinary(0, b, Plan::decode(b)) }
    pub fn plan_decode_terminal(b: &[u8]) -> Result<Plan, PlanError> { ordinary(1, b, Plan::decode_terminal(b)) }
    pub fn plan_decode_static(b: &'static [u8]) -> Result<Plan, PlanError> { ordinary(2, b, Plan::decode_static(b)) }
    pub fn plan_decode_snapshot(b: &[u8], entry: &str) -> Result<Plan, PlanError> {
        assert_eq!(entry, "snapshot");
        ordinary(3, b, Plan::decode_snapshot(b, entry))
    }
}
