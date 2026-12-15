mod selection;
use exact_plan::{Plan, Value};
use exact_static_web::{RustBakeEntry, RustBakeRefusal};
use exact_web_bake::{k, Module, Refusal, Work};
use std::{
    collections::BTreeSet,
    fs,
    io::{self, Read, Write},
    path::Path,
};

fn protocol(e: impl std::fmt::Display) -> RustBakeRefusal {
    RustBakeRefusal::new("web.rust-bake-protocol", e.to_string())
}
fn convert(e: Refusal) -> RustBakeRefusal {
    RustBakeRefusal {
        id: e.id.into(),
        detail: e.detail,
        source: e.source,
    }
}
fn usage(code: u32) -> RustBakeRefusal {
    let mut buf = [0; 128];
    let n = k::wb_usage(code, &mut buf).unwrap();
    protocol(std::str::from_utf8(&buf[..n as usize]).unwrap())
}
fn source_names(entry: &RustBakeEntry<'_>) -> BTreeSet<String> {
    entry.names().iter().map(|s| s.to_string()).collect()
}
fn build_app(
    mut args: impl Iterator<Item = String>,
    mut compile: impl FnMut(&Path, bool) -> Result<Plan, RustBakeRefusal>,
    mut build: impl FnMut(&Path, &str, &BTreeSet<String>) -> Result<(), RustBakeRefusal>,
) -> Result<(), RustBakeRefusal> {
    let mut args = args.by_ref().collect::<Vec<_>>().into_iter();
    let action = k::wb_build_args(args.len() as u32).unwrap();
    let path = args.next().ok_or_else(|| usage(action))?;
    let app = Path::new(&path).canonicalize().map_err(protocol)?;
    match action {
        1 => {}
        2 => return build(&app, &args.next().unwrap(), &args.collect()),
        code => return Err(usage(code)),
    }
    let json = fs::read(app.join("app.json")).map_err(protocol)?;
    let mut dst = vec![0; json.len()];
    let n = k::wb_package(&json, &mut dst).unwrap();
    if n == 0 {
        return Ok(());
    }
    if n == u32::MAX {
        let mut error = [0; 128];
        let n = k::wb_json_error(&json, &mut error).unwrap();
        return Err(protocol(std::str::from_utf8(&error[..n as usize]).unwrap()));
    }
    let package = std::str::from_utf8(&dst[..n as usize - 1]).unwrap();
    let mut mode = 0;
    while mode < 2 {
        let plan = compile(&app.join("app.contract"), mode == 1)?;
        match RustBakeEntry::new(&plan) {
            Ok(entry) => {
                build(&app, package, &source_names(&entry))?;
                mode = k::wb_mode(mode, b"", false).unwrap();
            }
            Err(e) => {
                mode = k::wb_mode(mode, e.id.as_bytes(), e.source.is_some()).unwrap();
                if mode == 3 {
                    return Err(e);
                }
            }
        }
    }
    Ok(())
}
fn trace_buf(buf: &[u8], n: u32) {
    eprintln!("{}", std::str::from_utf8(&buf[..n as usize]).unwrap());
}
fn plan(app: &Path, package: &str, stdout: &mut impl Write) -> Result<(), RustBakeRefusal> {
    let mut bytes = vec![];
    io::stdin()
        .lock()
        .read_to_end(&mut bytes)
        .map_err(protocol)?;
    let plan = Plan::decode(&bytes).map_err(protocol)?;
    drop(bytes);
    let entry = RustBakeEntry::new(&plan)?;
    let names = source_names(&entry);
    let start = std::time::Instant::now();
    let trace = cfg!(debug_assertions) && std::env::var_os("EXACT_WEB_BAKE_TRACE").is_some();
    let work = Work::default();
    let wasm = selection::build(app, package, &names, &work).map_err(convert)?;
    let module = Module::compile(&wasm, &work).map_err(convert)?;
    if trace {
        let list = selection::names_bytes(&names);
        let mut buf = vec![0; 128 + list.len() * 10];
        let n = k::wb_trace_module(&list, wasm.len() as u64, &mut buf).unwrap();
        trace_buf(&buf, n);
    }
    let mut batch = Some(module.batch(&work));
    let mut baked = None;
    let mut folded = None;
    let mut step = k::wb_publish(0, trace, false).unwrap();
    loop {
        let result = match step {
            1 => entry
                .evaluate(|input| {
                    let reply = batch.as_mut().unwrap().evaluate(input).map_err(convert)?;
                    if trace {
                        let tuple = format!(
                            "{:?}",
                            Value::from_bytes(input).map_err(|e| protocol(format!("{e:?}")))?
                        );
                        let mut buf = vec![0; 128 + tuple.len() * 10];
                        let n = k::wb_trace_tuple(tuple.as_bytes(), reply.len() as u64, &mut buf)
                            .unwrap();
                        trace_buf(&buf, n);
                    }
                    Value::from_bytes(&reply).map_err(|e| {
                        RustBakeRefusal::new(
                            "web.rust-bake-reply",
                            format!("Expected exactly one plan value: {e:?}"),
                        )
                    })
                })
                .map(|plan| baked = Some(plan)),
            2 => batch.take().unwrap().finish().map_err(convert),
            3 => {
                #[cfg(debug_assertions)]
                if trace {
                    let mut buf = [0; 256];
                    let n = k::wb_trace_work(
                        &work.counts().map(|n| n as u64),
                        start.elapsed().as_micros() as u64,
                        &mut buf,
                    )
                    .unwrap();
                    trace_buf(&buf, n);
                }
                Ok(())
            }
            4 => entry
                .fold(baked.take().unwrap())
                .map(|plan| folded = Some(plan)),
            5 => {
                let mut line = [0; 67];
                assert!(k::wb_line(&wasm, &mut line).unwrap());
                stdout.write_all(&line).map_err(protocol)
            }
            6 => stdout
                .write_all(&folded.take().unwrap().encode())
                .map_err(protocol),
            7 => stdout.flush().map_err(protocol),
            8 => return Ok(()),
            _ => unreachable!(),
        };
        step = k::wb_publish(step, trace, result.is_err()).unwrap();
        if step == 9 {
            return result;
        }
    }
}
fn main() -> std::process::ExitCode {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().unwrap_or_default();
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    let result = match k::wb_command(cmd.as_bytes(), args.len() as u32).unwrap() {
        1 => plan(
            Path::new(&args.next().unwrap()),
            &args.next().unwrap(),
            &mut stdout,
        ),
        2 | 3 => {
            let w = Work::default();
            build_app(
                args,
                |p, d| {
                    contract::compile_path_mapped_with_omissions(p, d)
                        .map(|(plan, _)| plan)
                        .map_err(|errors| protocol(contract::format_compile_errors(&errors)))
                },
                |app, pkg, names| {
                    selection::build(app, pkg, names, &w)
                        .map(|_| ())
                        .map_err(convert)
                },
            )
        }
        code => Err(usage(code)),
    };
    if let Err(e) = result {
        let src = e.source.as_deref().unwrap_or_default();
        let mut line = vec![0; 128 + 10 * (e.id.len() + e.detail.len() + src.len())];
        let n = k::wb_refusal(
            e.id.as_bytes(),
            e.detail.as_bytes(),
            src.as_bytes(),
            e.source.is_some(),
            2,
            &mut line,
        )
        .unwrap();
        let _ = stdout
            .write_all(&line[..n as usize])
            .and_then(|_| stdout.write_all(b"\n"))
            .and_then(|_| stdout.flush());
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
