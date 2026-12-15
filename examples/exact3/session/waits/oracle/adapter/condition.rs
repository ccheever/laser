use crate::{api::Until, wait_wire::*};
use contract_syntax::Expr;
use std::path::Path;

pub fn compile(app: &Path, expression: &str) -> Result<Until, String> {
    compile_checked(app, expression, true)
}
fn compile_checked(app: &Path, expression: &str, boolean: bool) -> Result<Until, String> {
    // A fresh caller id disambiguates simultaneous synchronous probes.
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let id = NEXT
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
        .map_err(|_| "wait identifier exhausted")?;
    let mut path_bytes = [0; 32];
    let mut ticket = [0; 3];
    let request = k::ses_wait_read(id, 1, &mut ticket, &mut path_bytes).unwrap();
    if request.op != 1 {
        return Err("invalid snapshot request".into());
    }
    let path = app.join(std::str::from_utf8(&path_bytes[..request.payload as usize]).unwrap());
    let (status, source) = match std::fs::read_to_string(&path) {
        Ok(bytes) => (0, bytes),
        Err(e) => (5, e.to_string()),
    };
    let done = k::SesCompletion {
        session: request.session,
        epoch: request.epoch,
        serial: request.serial,
        resource: request.resource,
        payload: 0,
        status,
        count: source.len() as u64,
    };
    match k::ses_wait_receive(&done, &mut ticket, source.as_bytes()).unwrap() {
        0 => (),
        5 => return Err(source),
        _ => return Err("invalid snapshot completion".into()),
    }
    let x = expression.as_bytes();
    let probe = text(|dst| k::ses_wait_probe(x, dst))?;
    let file = contract_syntax::parse(&probe).map_err(|e| e.to_string())?;
    let root = &file.components[0];
    let binary = match root.derives.first().map(|r| &r.expr) {
        Some(Expr::Binary(op, ..)) => *op as u32,
        _ => u32::MAX,
    };
    let mut spans = [0; 4];
    let mut stack = vec![0; x.len() + 1];
    let (count, _) = output(|dst| {
        k::ses_wait_shape(
            x,
            width(root.derives.len()),
            width(root.states.len()),
            width(root.view.len()),
            binary,
            &mut stack,
            &mut spans,
            dst,
        )
    })?;
    let file = contract_syntax::parse(&source).map_err(|e| e.to_string())?;
    let line = file.components.get(1).map_or(0, |c| c.span.line);
    let mut names = [0; 6];
    let input = text(|dst| {
        k::ses_compile_wait(source.as_bytes(), x, line, count, &spans, &mut names, dst)
    })?;
    let names: Vec<_> = names[..count as usize * 2]
        .chunks_exact(2)
        .map(|p| input[p[0] as usize..(p[0] + p[1]) as usize].to_owned())
        .collect();
    let plan = contract::compile_path_source(&path, &input).map_err(|e| e.to_string())?;
    let id = k::ses_wait_derive(&derives(&plan), names[0].as_bytes()).unwrap();
    let kind = plan
        .derives
        .get(id as usize)
        .map_or(u32::MAX, |d| plan.type_(d.ty).kind as u32);
    output(|dst| k::ses_wait_admit(x, kind, boolean, dst))?;
    let schema = exact_plan_observe::state_schema(&plan)?;
    let plan = plan.encode();
    let paths = crate::observed::paths(&plan, &names)?;
    let names = strings(&names);
    let paths = strings(&paths);
    let mut region = vec![0; plan.len() + schema.len() + names.len() + paths.len() + x.len()];
    let published = k::ses_wait_freeze(&plan, schema.as_bytes(), &paths, &names, x, &mut region)
        .map_err(|e| format!("wait publication trapped {e:?}"))?;
    if published.expression == 0 {
        return Err("invalid wait publication".into());
    }
    let piece = |from: u32, to: u32| &region[from as usize..to as usize];
    let string = |b: &[u8]| std::str::from_utf8(b).unwrap().to_owned();
    let decode = |raw: &[u8]| {
        let at = |i: usize| u32::from_le_bytes(raw[i..i + 4].try_into().unwrap()) as usize;
        (4..at(0))
            .step_by(4)
            .map(|i| string(&raw[at(i - 4)..at(i)]))
            .collect::<Vec<_>>()
    };
    Ok(Until::State {
        plan: piece(published.plan, published.schema).to_vec(),
        expression: string(&region[published.expression as usize..]),
        names: decode(piece(published.names, published.expression)),
        read: exact_session_host::StateRead {
            schema: string(piece(published.schema, published.paths)),
            paths: decode(piece(published.paths, published.names)),
        },
    })
}

fn answer_for(
    until: &Until,
    answer: Result<Vec<String>, String>,
) -> (bool, &str, Result<Vec<String>, String>) {
    let state = matches!(until, Until::State { .. });
    let evaluate = k::ses_wait_dispatch(state, answer.is_err()).unwrap();
    if let Until::State {
        expression,
        plan,
        names,
        read,
    } = until
    {
        let result = if evaluate {
            crate::observed::observed(plan, names, &read.paths, &answer.unwrap())
        } else {
            answer
        };
        (state, expression, result)
    } else {
        (state, "", answer)
    }
}
pub fn values(until: &Until, answer: Result<Vec<String>, String>) -> Result<Vec<String>, String> {
    let (state, x, r) = answer_for(until, answer);
    output(|dst| k::ses_values(state, r.is_err(), x.as_bytes(), error(&r), dst))?;
    r
}
fn error(r: &Result<Vec<String>, String>) -> &[u8] {
    r.as_ref().err().map_or(&[], |e| e.as_bytes())
}
fn get(v: &[String], i: usize) -> &[u8] {
    v.get(i).map_or(&[], |s| s.as_bytes())
}
pub fn evaluate(until: &Until, answer: Result<Vec<String>, String>) -> Result<String, String> {
    let (state, x, r) = answer_for(until, answer);
    let v = r.as_deref().unwrap_or(&[]);
    text(|dst| {
        k::ses_evaluate(
            state,
            r.is_err(),
            x.as_bytes(),
            error(&r),
            width(v.len()),
            get(v, 0),
            get(v, 1),
            get(v, 2),
            dst,
        )
    })
}
#[allow(dead_code)]
pub fn observation(expression: &str, v: Vec<String>) -> Result<String, String> {
    text(|dst| {
        k::ses_observation(
            expression.as_bytes(),
            width(v.len()),
            get(&v, 0),
            get(&v, 1),
            get(&v, 2),
            dst,
        )
    })
}
pub fn presented(
    engine: u64,
    applied: u64,
    presented: u64,
    wanted: u64,
    hostless: bool,
) -> Result<String, String> {
    text(|dst| k::ses_wait_revisions(engine, applied, presented, wanted, hostless, dst))
}
#[cfg(test)]
#[path = "condition_tests.rs"]
mod tests;
