use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use web_records_k::ffi as k;

// K owns output length. A short ABI buffer is discarded before retry.
pub(crate) fn bytes(mut emit: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> Vec<u8> {
    let mut dst = vec![0; 1024];
    loop {
        match emit(&mut dst).unwrap() {
            -1 => dst.resize(dst.len().checked_mul(2).unwrap(), 0),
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
    let json = bytes(|dst| {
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
    let json = bytes(|dst| {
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
