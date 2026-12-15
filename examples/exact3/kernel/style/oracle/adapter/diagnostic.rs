struct DiagnosticHost(std::io::StderrLock<'static>);

fn reply(result: std::io::Result<usize>) -> (u32, u32) {
    match result {
        Ok(n) => (0, n as u32),
        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => (1, 0),
        Err(_) => (2, 0),
    }
}

impl std::fmt::Write for DiagnosticHost {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        use std::io::Write;
        let bytes = text.as_bytes();
        let mut r = laser_style::ks_lib_diagnostic(bytes, 7, 0, 0, 0).unwrap();
        loop {
            match r.op {
                2 => {
                    let first = r.first as usize;
                    let (status, n) = reply(self.0.write(&bytes[first..first + r.count as usize]));
                    r = laser_style::ks_lib_diagnostic(bytes, r.op, r.first, status, n).unwrap();
                }
                8 => return Ok(()),
                9 => return Err(std::fmt::Error),
                _ => unreachable!(),
            }
        }
    }
}

/// Execute the requested stderr operations and stream caller-supplied formatting.
#[doc(hidden)]
pub fn diagnostic(args: std::fmt::Arguments<'_>) {
    use std::io::Write;
    let mut guard = None;
    let mut r = laser_style::ks_lib_diagnostic(&[], 0, 0, 0, 0).unwrap();
    loop {
        let (status, n) = match r.op {
            1 => {
                guard = Some(DiagnosticHost(std::io::stderr().lock()));
                (0, 0)
            }
            6 => match std::fmt::write(guard.as_mut().unwrap(), args) {
                Ok(()) => (0, 0),
                Err(_) => (2, 0),
            },
            3 => reply(guard.as_mut().unwrap().0.write(&[r.key as u8])),
            4 => {
                drop(guard.take());
                (0, 0)
            }
            5 => return,
            _ => unreachable!(),
        };
        r = laser_style::ks_lib_diagnostic(&[], r.op, r.first, status, n).unwrap();
    }
}
