#[doc(hidden)]
pub fn diagnostic(args: std::fmt::Arguments<'_>) {
    storage_diagnostic(3, "", 0, 0, Some(args))
}

fn storage_diagnostic(
    kind: u32,
    text: &str,
    a: u32,
    b: u32,
    args: Option<std::fmt::Arguments<'_>>,
) {
    use std::io::Write;
    let mut guard = None;
    let mut body = Vec::new();
    let mut req = laser_style::KsRequest::default();
    let (mut status, mut written) = (0, 0);
    loop {
        req = laser_style::ks_storage_stderr(&body, req, status, written).unwrap();
        let reply = match req.op {
            1 => {
                guard = Some(std::io::stderr().lock());
                // Only an opaque caller-supplied formatter needs a Rust callback.
                let owned;
                let input = match args {
                    None => text,
                    Some(args) => match args.as_str() {
                        Some(s) => s,
                        None => {
                            owned = std::fmt::format(args);
                            &owned
                        }
                    },
                };
                body.resize(64, 0);
                loop {
                    let n = laser_style::ks_storage_render(kind, input.as_bytes(), a, b, &mut body)
                        .unwrap();
                    let n = u32::try_from(n).expect("invalid diagnostic input") as usize;
                    let fits = n <= body.len();
                    body.resize(n, 0);
                    if fits {
                        break;
                    }
                }
                Ok(0)
            }
            2 => {
                let first = req.first as usize;
                guard
                    .as_mut()
                    .unwrap()
                    .write(&body[first..first + req.count as usize])
            }
            3 => guard.as_mut().unwrap().write(&[req.key as u8]),
            4 => {
                drop(guard.take());
                Ok(0)
            }
            5 => return,
            _ => unreachable!(),
        };
        (status, written) = match reply {
            Ok(n) => (0, u32::try_from(n).unwrap()),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => (1, 0),
            Err(_) => (2, 0),
        };
    }
}
