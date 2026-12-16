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
// BTreeSet is required by the original private callback signature.
// K returns the ordered unique indices. The host reboxes those names.
fn ordered_names(items: Vec<String>) -> BTreeSet<String> {
    let mut text = Vec::new();
    let mut ends = vec![0];
    for item in &items {
        text.extend(item.as_bytes());
        ends.push(text.len().try_into().unwrap());
    }
    let mut ids = vec![0; items.len()];
    let n = k::wb_sources(&text, &ends, &mut ids).unwrap();
    ids[..n as usize]
        .iter()
        .map(|&i| items[i as usize].clone())
        .collect()
}
fn source_names(entry: &RustBakeEntry<'_>) -> BTreeSet<String> {
    ordered_names(entry.names().iter().map(|s| s.to_string()).collect())
}
fn build_app(
    args: impl Iterator<Item = String>,
    mut compile: impl FnMut(&Path, bool) -> Result<Plan, RustBakeRefusal>,
    mut build: impl FnMut(&Path, &str, &BTreeSet<String>) -> Result<(), RustBakeRefusal>,
) -> Result<(), RustBakeRefusal> {
    let args: Vec<_> = args.collect();
    // A count past u32 reaches K as u32::MAX, in the class of every count
    // above two, which Rust treats alike; no OS passes so many arguments.
    let argc = u32::try_from(args.len()).unwrap_or(u32::MAX);
    let mut app = std::path::PathBuf::new();
    let mut names = BTreeSet::new();
    let mut json = Vec::new();
    let mut package = Vec::new();
    let mut size = 0;
    let mut step = k::wb_prepare(0, argc, 0, false, b"", false).unwrap();
    loop {
        let mut entry_error = None;
        let result = match step {
            1 => Path::new(&args[0])
                .canonicalize()
                .map(|p| app = p)
                .map_err(protocol),
            2 => build(&app, &args[1], &ordered_names(args[2..].to_vec())),
            3 => fs::read(app.join("app.json"))
                .map(|data| {
                    json = data;
                    package.resize(json.len(), 0);
                    size = k::wb_package(&json, &mut package).unwrap();
                })
                .map_err(protocol),
            4 | 6 => compile(&app.join("app.contract"), step == 6).map(|plan| {
                match RustBakeEntry::new(&plan) {
                    Ok(entry) => names = source_names(&entry),
                    Err(e) => entry_error = Some(e),
                }
            }),
            5 | 7 => build(
                &app,
                std::str::from_utf8(&package[..size as usize - 1]).unwrap(),
                &names,
            ),
            8 => return Ok(()),
            10 => return Err(usage(5)),
            11 => {
                let mut error = [0; 128];
                let n = k::wb_json_error(&json, &mut error).unwrap();
                return Err(protocol(std::str::from_utf8(&error[..n as usize]).unwrap()));
            }
            _ => unreachable!(),
        };
        let (id, source) = entry_error
            .as_ref()
            .map(|e| (e.id.as_bytes(), e.source.is_some()))
            .unwrap_or((&[], false));
        step = k::wb_prepare(step, argc, size, result.is_err(), id, source).unwrap();
        if step == 9 {
            return entry_error.map_or(result, Err);
        }
    }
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
                        u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX),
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
    let result = match k::wb_command(cmd.as_bytes(), u32::try_from(args.len()).unwrap_or(u32::MAX)).unwrap() {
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
