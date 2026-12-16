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

// Keep the fixed fields in the ordinary K answer. Transfer long strings
// separately as typed byte ranges, without constructing escaped JSON for
// them. The offsets returned by K refer to the assembled UTF-8 field.
const PART: usize = 1 << 20;
fn parts(pass: &str, value: &str) -> (String, [u64; 4]) {
    let mut state = [0; 4];
    let mut result = vec![0; value.len()];
    let mut start = 0;
    loop {
        let end = (start + PART).min(value.len());
        let n = k::web_records_diag_part(
            pass.as_bytes(),
            &value.as_bytes()[start..end],
            &mut state,
            &mut result[start..end],
        )
        .unwrap();
        assert_eq!(n, (end - start) as i64);
        assert_eq!(state[0], end as u64);
        if end == value.len() {
            break;
        }
        start = end;
    }
    (String::from_utf8(result).unwrap(), state)
}

pub(crate) fn refusal(id: Id, message: impl Into<String>, fix: impl Into<String>) -> Diagnostic {
    let (msg, fix) = (message.into(), fix.into());
    let separate = msg.len().max(fix.len()).max(id.name.len()) >= PART;
    let field = |s: &str| if separate { 0 } else { s.len() };
    let json = bytes(|dst| {
        k::web_records_refusal(
            &id.name.as_bytes()[..field(id.name)],
            id.class as u32,
            id.severity == Severity::Warning,
            &msg.as_bytes()[..field(&msg)],
            &fix.as_bytes()[..field(&fix)],
            dst,
        )
    });
    let mut answer = unpack(&json);
    if separate {
        answer.id = parts("", id.name).0;
        answer.message = parts("", &msg).0;
        answer.fixes[0].title = parts("", &fix).0;
    }
    answer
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
    let separate = error.message.len().max(error.id.len()) >= PART;
    let id = if error.id.len() >= PART {
        ""
    } else {
        &error.id
    };
    let msg = if separate { "" } else { &error.message };
    let json = bytes(|dst| {
        k::web_records_compiler_refusal(
            error.pass.as_bytes(),
            id.as_bytes(),
            msg.as_bytes(),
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
    let mut answer = unpack(&json);
    if separate {
        let (message, [_, app_mode, pointer_end, fix_start]) = parts(error.pass, &error.message);
        if app_mode != 0 {
            answer.id = parts("", &error.id).0;
            answer.actual = (pointer_end != 0).then(|| message[..pointer_end as usize].into());
            answer.fixes[0].title = message[fix_start as usize..].into();
        }
        answer.message = message;
    }
    answer
}
