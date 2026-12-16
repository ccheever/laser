use crate::{
    args::{arguments, Words},
    bridge::library as k,
    emit, grammar, ops, panic_record, parse, render, spec, table, VERSION,
};
use exact_op::{Envelope, Outcome, Receipt};
use serde_json::Value;
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    time::Instant,
};

fn row(n: usize) -> Option<&'static spec::OpSpec> {
    n.checked_sub(1).map(|i| &table::OPERATIONS[i])
}
pub fn operation(verb: &str) -> Option<&'static spec::OpSpec> {
    row(k::xcli_operation(verb.as_bytes()).unwrap() as usize)
}

fn receipt(argv: Vec<String>, input: Value, started: Instant) -> Receipt {
    Receipt {
        tool: "exact".into(),
        version: VERSION.into(),
        argv,
        input,
        elapsed_ms: started.elapsed().as_millis() as u64,
    }
}
fn emit_std(e: &Envelope, json: bool) -> i32 {
    emit(
        e,
        json,
        &mut std::io::stdout().lock(),
        &mut std::io::stderr().lock(),
    )
}
fn install(argv: Vec<String>, json: bool) {
    let started = Instant::now();
    std::panic::set_hook(Box::new(move |info| {
        let mut state = [0; 2];
        let mut req = 0;
        let mut reply = 0;
        let mut envelope = None;
        let mut code = None;
        loop {
            req = k::xcli_invoke(3, req, reply, &mut state).unwrap();
            reply = 1;
            match req {
                13 => {
                    envelope = Some(render::finish(
                        None,
                        Outcome::refused(vec![panic_record(info)]),
                        receipt(argv.clone(), Value::Null, started),
                        false,
                    ))
                }
                11 => code = Some(emit_std(envelope.as_ref().unwrap(), json)),
                14 => std::process::exit(code.unwrap()),
                _ => unreachable!(),
            }
        }
    }));
}
fn drive(mode: u32, args: &[OsString], cwd: &Path) -> (Envelope, i32) {
    let mut cwd = cwd.to_owned();
    let mut state = [0; 2];
    let mut req = 0;
    let mut reply = 0;
    let mut started = None;
    let mut words: Option<Words> = None;
    let mut parsed = None;
    let mut outcome = None;
    let mut envelope = None;
    let mut code = 0;
    loop {
        req = k::xcli_invoke(mode, req, reply, &mut state).unwrap();
        reply = 1;
        match req {
            1 => {
                let w = arguments(args);
                install(w.argv, w.json);
            }
            2 => match std::env::current_dir() {
                Ok(p) => cwd = p,
                Err(_) => reply = 2,
            },
            3 => cwd = PathBuf::from("."),
            4 => {
                started = Some(Instant::now());
                let w = arguments(args);
                if !w.findings.is_empty() {
                    reply = 2
                }
                words = Some(w);
            }
            5 => {
                started = Some(Instant::now());
                words.get_or_insert_with(|| arguments(args));
            }
            6 => {
                let w = words.as_mut().unwrap();
                let result = parse::parse(&grammar(), &w.argv[1..], &cwd);
                match result {
                    Ok(x) => parsed = Some(x),
                    Err(errors) => {
                        w.findings = errors;
                        reply = 2
                    }
                }
            }
            7 => {
                let (op, r) = parsed.as_ref().unwrap();
                outcome = Some((op.handler)(r));
            }
            8 => {
                let (op, r) = parsed.as_mut().unwrap();
                let (strict, input) = render::receipt_input(r);
                let rec = receipt(std::mem::take(&mut r.argv), input, started.unwrap());
                envelope = Some(render::finish(
                    Some(op.verb),
                    outcome.take().unwrap(),
                    rec,
                    strict,
                ));
            }
            9 => {
                let w = words.as_mut().unwrap();
                let rec = receipt(std::mem::take(&mut w.argv), Value::Null, started.unwrap());
                envelope = Some(render::finish(
                    row(w.verb).map(|op| op.verb),
                    Outcome::refused(std::mem::take(&mut w.findings)),
                    rec,
                    w.strict,
                ));
            }
            10 => {
                let (op, r) = parsed.as_ref().unwrap();
                ops::feedback::record_cli_exit(&cwd, op.verb, r.host, envelope.as_ref().unwrap());
            }
            11 => code = emit_std(envelope.as_ref().unwrap(), words.as_ref().unwrap().json),
            12 => return (envelope.unwrap(), code),
            _ => unreachable!("invalid command completion"),
        }
    }
}
pub fn run(args: &[String], cwd: &Path) -> Envelope {
    drive(2, &args.iter().map(OsString::from).collect::<Vec<_>>(), cwd).0
}
pub fn run_os(args: &[OsString], cwd: &Path) -> Envelope {
    drive(1, args, cwd).0
}
pub fn main(args: Vec<OsString>) -> i32 {
    drive(0, &args, Path::new("")).1
}
