use crate::{api::Until, wait_wire::*};
use contract_syntax::Expr;
use std::path::Path;

pub fn compile(app: &Path, expression: &str) -> Result<Until, String> {
    compile_checked(app, expression, true)
}
fn compile_checked(app: &Path, expression: &str, boolean: bool) -> Result<Until, String> {
    let path = app.join("app.contract");
    let source = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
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
    Ok(Until::State {
        expression: expression.into(),
        plan,
        names,
        read: exact_session_host::StateRead { paths, schema },
    })
}

fn answer_for(
    until: &Until,
    answer: Result<Vec<String>, String>,
) -> (bool, &str, Result<Vec<String>, String>) {
    match until {
        Until::State {
            expression,
            plan,
            names,
            read,
        } => (
            true,
            expression,
            answer.and_then(|v| crate::observed::observed(plan, names, &read.paths, &v)),
        ),
        _ => (false, "", answer),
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
