use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use web_records_k::ffi as k;

// K owns output length. A short ABI buffer is discarded before retry.
pub(crate) fn bytes(emit: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> Vec<u8> {
    bytes_for(1024, emit)
}

fn bytes_for(
    minimum: usize,
    mut emit: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>,
) -> Vec<u8> {
    // At 2^31 the last legal retry has 2^32 - 1 bytes. Discard the
    // partial output: the writer restarts at byte zero on every attempt.
    let max = u32::MAX as usize;
    let mut size = minimum
        .max(1024)
        .checked_next_power_of_two()
        .unwrap_or(max)
        .min(max);
    loop {
        let mut dst = vec![0; size];
        match emit(&mut dst).unwrap() {
            -1 => {
                assert!(size < max, "output exceeds the u32 slice ABI");
                size = size.saturating_mul(2).min(max);
            }
            n => {
                let n = usize::try_from(n).expect("invalid ABI payload");
                assert!(n <= dst.len());
                dst.truncate(n);
                return dst;
            }
        }
    }
}

pub(crate) fn refusal(id: Id, message: impl Into<String>, fix: impl Into<String>) -> Diagnostic {
    let (msg, fix) = (message.into(), fix.into());
    let json = bytes_for(msg.len().max(fix.len()), |dst| {
        k::web_records_refusal(
            id.name.as_bytes(),
            id.class as u32,
            id.severity == Severity::Warning,
            msg.as_bytes(),
            fix.as_bytes(),
            dst,
        )
    });
    unpack(&json)
}

pub(crate) fn compiler_refusal(
    error: contract::CompileError,
    entry: &Path,
    app: &Path,
) -> Diagnostic {
    let file = bytes(|dst| {
        k::web_records_compiler_file(
            error.file.is_some(),
            error
                .file
                .as_deref()
                .map_or(&[][..], |p| p.as_os_str().as_bytes()),
            entry.as_os_str().as_bytes(),
            dst,
        )
    });
    let (ok, text) = Effects::new(1).read(Path::new(std::ffi::OsStr::from_bytes(&file)));
    let mut name = vec![0; file.len() * 3];
    let span = error.span;
    let json = bytes_for(error.message.len(), |dst| {
        k::web_records_compiler_refusal(
            error.pass.as_bytes(),
            error.id.as_bytes(),
            error.message.as_bytes(),
            app.as_os_str().as_bytes(),
            &file,
            &text,
            ok,
            span.line,
            span.col,
            span.end_col,
            &mut name,
            dst,
        )
    });
    unpack(&json)
}
