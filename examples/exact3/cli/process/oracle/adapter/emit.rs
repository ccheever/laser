use crate::{bridge::library as k, operation, output_failed, render};
use exact_op::{Envelope, Outcome};
use std::io::{ErrorKind, Write};

pub fn emit(envelope: &Envelope, json: bool, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut state = [0; 6];
    let mut request = 0;
    let mut reply = 0;
    let mut count = 0;
    let mut text = Vec::new();
    let mut detail = String::new();
    loop {
        request = k::xcli_emit(
            json,
            envelope.exit_code as u32,
            request,
            reply,
            count,
            &mut state,
        )
        .unwrap();
        count = 0;
        let result = match request {
            1 | 2 | 7 | 8 => {
                text = match request {
                    1 => render::json(envelope),
                    2 => render::envelope(envelope).into_bytes(),
                    _ => {
                        let name = if request == 7 { "stdout" } else { "stderr" };
                        let mut buf = vec![0; detail.len() + 64];
                        let size = k::xcli_emit_detail(state[4] == 2, detail.as_bytes(), &mut buf)
                            .unwrap();
                        let message = std::str::from_utf8(&buf[..size as usize]).unwrap();
                        let failed = render::finish(
                            envelope.verb.as_deref().and_then(operation).map(|o| o.verb),
                            Outcome::refused(vec![output_failed(name, message)]),
                            envelope.receipt.clone(),
                            false,
                        );
                        render::envelope(&failed).into_bytes()
                    }
                };
                reply = 1;
                count = text.len().try_into().unwrap();
                continue;
            }
            3 | 4 => {
                let stream: &mut dyn Write = if request == 3 { &mut *out } else { &mut *err };
                stream
                    .write(&text[state[1] as usize..state[2] as usize])
                    .map(|n| {
                        count = n.try_into().unwrap();
                        2
                    })
            }
            5 => out.flush().map(|_| 3),
            6 => err.flush().map(|_| 3),
            9 => return state[3] as i32,
            _ => unreachable!("invalid stream completion"),
        };
        reply = match result {
            Ok(status) => status,
            Err(e) => {
                detail = e.to_string();
                match e.kind() {
                    ErrorKind::BrokenPipe => 4,
                    ErrorKind::Interrupted => 5,
                    _ => 6,
                }
            }
        };
    }
}
