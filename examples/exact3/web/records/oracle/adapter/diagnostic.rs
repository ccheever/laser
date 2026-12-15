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
    serde_json::from_slice(&json).unwrap()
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
    let text = std::fs::read(Path::new(std::ffi::OsStr::from_bytes(&file)));
    let mut name = vec![0; file.len() * 3];
    let span = error.span;
    let json = bytes(|dst| {
        k::web_records_compiler_refusal(
            error.pass.as_bytes(),
            error.id.as_bytes(),
            error.message.as_bytes(),
            app.as_os_str().as_bytes(),
            &file,
            text.as_deref().unwrap_or(&[]),
            text.is_ok(),
            span.line,
            span.col,
            span.end_col,
            &mut name,
            dst,
        )
    });
    serde_json::from_slice(&json).unwrap()
}

pub fn usage(message: impl Into<String>) -> exact_op::Envelope {
    let msg = message.into();
    let json = bytes(|dst| k::web_usage(msg.as_bytes(), env!("CARGO_PKG_VERSION").as_bytes(), dst));
    let mut obj: serde_json::Value = serde_json::from_slice(&json).unwrap();
    let mut receipt = obj["receipt"].take();
    let mut next = obj["next"].take();
    let mut commands = Vec::new();
    for row in next.as_array_mut().unwrap() {
        commands.push(exact_op::Next {
            argv: serde_json::from_value(row["argv"].take()).unwrap(),
            why: serde_json::from_value(row["why"].take()).unwrap(),
            applicability: serde_json::from_value(row["applicability"].take()).unwrap(),
        });
    }
    assert_eq!(obj["verdict"], "usage");
    assert_eq!(obj["artifacts"], serde_json::json!([]));
    exact_op::Envelope {
        envelope: serde_json::from_value(obj["envelope"].take()).unwrap(),
        verb: serde_json::from_value(obj["verb"].take()).unwrap(),
        verdict: exact_op::Verdict::Usage,
        exit_code: serde_json::from_value(obj["exit_code"].take()).unwrap(),
        result: obj["result"].take(),
        findings: serde_json::from_value(obj["findings"].take()).unwrap(),
        next: commands,
        artifacts: vec![],
        text: String::new(),
        receipt: exact_op::Receipt {
            tool: serde_json::from_value(receipt["tool"].take()).unwrap(),
            version: serde_json::from_value(receipt["version"].take()).unwrap(),
            argv: serde_json::from_value(receipt["argv"].take()).unwrap(),
            input: receipt["input"].take(),
            elapsed_ms: serde_json::from_value(receipt["elapsed_ms"].take()).unwrap(),
        },
    }
}
