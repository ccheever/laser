use contract_syntax::Expr;
use exact_kernel_style::{StyleId, StyleProps, StyleValue, StyleValueError};
pub(crate) struct RoleEdit {
    word: String,
    hint: [u32; 3],
}
pub(crate) fn role_hint(text: &str, colour: bool) -> Option<RoleEdit> {
    let mut hint = [0; 3];
    let tag = cl_ffi::cl_edits_role_hint(text.as_bytes(), colour, &mut hint).unwrap();
    crate::values_ffi::trace("role_hint");
    match tag {
        0 => None,
        1 => Some(RoleEdit {
            word: text[hint[0] as usize..hint[1] as usize].into(),
            hint,
        }),
        _ => panic!("invalid hint"),
    }
}
fn render(mut dst: Vec<u8>, n: u32) -> String {
    assert!(n as usize <= dst.len());
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
impl RoleEdit {
    pub(crate) fn shifted(mut self, offset: usize) -> Self {
        assert!(cl_ffi::cl_edits_shifted(&mut self.hint, offset.try_into().unwrap()).unwrap());
        self
    }
    pub(crate) fn clause(&self) -> String {
        let mut dst = vec![0; 512 + self.word.len()];
        let n = cl_ffi::cl_edits_clause(self.word.as_bytes(), self.hint[2], &mut dst).unwrap();
        render(dst, n)
    }
    pub(crate) fn lead(&self, attr: &str, text: &str) -> String {
        let mut dst = vec![0; 512 + attr.len() + 3 * text.len()];
        let n = cl_ffi::cl_edits_lead(
            attr.as_bytes(),
            text.as_bytes(),
            self.word.as_bytes(),
            &self.hint,
            &mut dst,
        )
        .unwrap();
        render(dst, n)
    }
}
pub(crate) fn value_edit(
    name: &str,
    value: &Expr,
    rows: &[StyleId],
    error: &StyleValueError,
) -> Option<String> {
    let (kind, text) = crate::values_ffi::string(value);
    let err = match error {
        StyleValueError::BadColor { .. } => 1,
        StyleValueError::WrongKind { .. } => 2,
        _ => 0,
    };
    let mut dst = vec![0; 1024 + name.len() + 5 * text.len()];
    let mut folds = vec![];
    let mut probes = vec![];
    let mut number = [0];
    loop {
        let result = cl_ffi::cl_edits_value(
            name.as_bytes(),
            text,
            kind == 1,
            err,
            &folds,
            &probes,
            u32::try_from(rows.len()).expect("projection exceeds the K u32 limit"),
            &mut number,
            &mut dst,
        )
        .unwrap();
        crate::values_ffi::trace("value_edit");
        let n = result as u32;
        match result >> 32 {
            0 => return None,
            1 => return Some(render(dst, n)),
            2 => {
                let design = std::str::from_utf8(&dst[..n as usize]).unwrap();
                let ok = exact_forma::parse(design)
                    .is_ok_and(|d| exact_forma::check_design(d, &crate::theme::vocab()).is_ok());
                folds.push(ok as u8);
            }
            3 => {
                probes = rows
                    .iter()
                    .map(|r| {
                        1 + StyleProps::default()
                            .set_dynamic(*r, &StyleValue::Number(f64::from_bits(number[0])))
                            .is_err() as u8
                    })
                    .collect()
            }
            _ => panic!("invalid edit"),
        }
    }
}
