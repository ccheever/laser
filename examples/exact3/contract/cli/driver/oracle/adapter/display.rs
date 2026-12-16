use super::{CompileError, display_rows::Rows};

pub(super) fn display(errors: &[CompileError]) -> String {
    let mut batch = Rows::new();
    for e in errors {
        batch.push(
            e.is_warning() as u32,
            &e.span,
            e.file.as_deref(),
            &e.id,
            &e.message,
        );
        for r in e.related.iter() {
            batch.push(2, &r.span, r.file.as_deref(), "", &r.note);
        }
    }
    let mut dst = vec![0u8; 128];
    loop {
        let n = cli_k::cli_format_compile_errors(&batch.text, &batch.rows, &mut dst).unwrap();
        if n != -1 {
            dst.truncate(n.try_into().unwrap());
            return String::from_utf8(dst).unwrap();
        }
        let next = dst.len().saturating_mul(2).min(u32::MAX as usize);
        assert!(next > dst.len());
        dst.resize(next, 0);
    }
}
