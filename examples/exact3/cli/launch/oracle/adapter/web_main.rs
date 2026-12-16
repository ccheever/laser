pub fn main() {
    use std::io::Write;
    let (args, valid) = k::web_args();
    let mut opts = [0; 15];
    let (input, mut message) = match options(&args, valid, &mut opts) {
        Ok(v) => (Some(v), String::new()),
        Err(e) => (None, e),
    };
    let mut state = [0; 3];
    let mut op = 0;
    let mut code = 0;
    let mut reply = 0;
    let mut revision = String::new();
    let mut result: Option<exact_op::Envelope> = None;
    let mut output = vec![];
    let mut buf = vec![0; 128];
    loop {
        buf.resize(128 + message.len(), 0);
        op = k::xcli_web_step(
            &opts,
            op,
            reply,
            code,
            message.as_bytes(),
            &mut state,
            &mut buf,
        )
        .unwrap();
        let text = std::str::from_utf8(&buf[..state[2] as usize]).unwrap();
        reply = 1;
        let e = match op {
            1 => match exact_cli::build_why::revision() {
                Ok(v) => {
                    revision = v;
                    continue;
                }
                Err(e) => {
                    reply = 2;
                    message = e;
                    continue;
                }
            },
            2 => exact_static_web::usage(&message),
            3..=6 => {
                let o = input.as_ref().unwrap();
                let rec = exact_static_web::build_record::Recording {
                    toolchain: &revision,
                    previous: o.previous.as_deref(),
                };
                match op {
                    3 => exact_static_web::build_recorded_embed(
                        &o.build,
                        o.embed.as_ref().unwrap(),
                        Some(&rec),
                    ),
                    4 => exact_static_web::build_recorded_with_agent_manifest(&o.build, Some(&rec)),
                    5 => exact_static_web::build_recorded_with_measure(
                        &o.build,
                        Some(&rec),
                        exact_static_web::Measure::RawOnly,
                    ),
                    _ => exact_static_web::build_recorded(&o.build, Some(&rec)),
                }
            }
            7 => {
                if let Some(obj) = result.as_mut().unwrap().result.as_object_mut() {
                    obj.remove(text);
                }
                continue;
            }
            8 => {
                let e = result.as_mut().unwrap();
                e.receipt.argv = args.clone();
                output = exact_cli::render::web_output(e, opts[13] != 0);
                continue;
            }
            9 => {
                if let Err(e) = std::io::stdout().lock().write_all(&output) {
                    reply = 2;
                    message = e.to_string()
                }
                continue;
            }
            10 => {
                eprint!("{text}");
                continue;
            }
            11 => std::process::exit(state[1] as i32),
            _ => unreachable!(),
        };
        code = e.exit_code as u32;
        result = Some(e);
    }
}
