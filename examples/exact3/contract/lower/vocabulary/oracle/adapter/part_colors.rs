//! Selection and scrollbar color services backed by the K component scanner.
use crate::{cl_ffi, LowerError, Lowerer};
use contract_syntax::{Attr, Expr};
use contract_types::{Scope, Ty};
use exact_kernel_style::StyleId;

pub(crate) fn declaration(name: &str) -> Option<(&'static str, &'static str)> {
    let i = cl_ffi::cl_part_colors_declaration(name.as_bytes()).unwrap();
    COLORS.get(i as usize).map(|row| (row.1, row.2))
}

/// CSS property for a reserved plan key.
pub fn property(key: &str) -> Option<&'static str> {
    let i = cl_ffi::cl_part_colors_property(key.as_bytes()).unwrap();
    COLORS.get(i as usize).map(|row| row.2)
}

fn project(value: &str, spans: [u32; 4], count: u32) -> Vec<&str> {
    spans
        .chunks_exact(2)
        .take(count as usize)
        .map(|p| &value[p[0] as usize..p[1] as usize])
        .collect()
}

/// Borrow each color from its authored literal.
pub fn components<'a>(property: &str, value: &'a str) -> Result<Vec<&'a str>, &'static str> {
    let mut spans = [0; 4];
    let count =
        cl_ffi::cl_part_colors_components(property.as_bytes(), value.as_bytes(), &mut spans)
            .unwrap();
    match count {
        0..=2 => Ok(project(value, spans, count)),
        3 => Err(PAIR_ERROR),
        _ => panic!("invalid component projection"),
    }
}

impl Lowerer<'_> {
    pub(crate) fn check_part_colors(
        &self,
        property: &str,
        attr: &Attr,
        scope: &Scope,
    ) -> Result<(), LowerError> {
        let (text, row) = crate::dataset::project_row(std::iter::once(attr));
        let value = std::str::from_utf8(&text[row[2] as usize..row[3] as usize]).unwrap();
        let span = match &attr.value {
            Expr::Str(_, s) => *s,
            _ => attr.span,
        };
        let mut message = vec![0; 128 + attr.name.len()];
        let mut spans = [0; 4];
        let reply = cl_ffi::cl_part_colors_check_part_colors(
            property.as_bytes(),
            &text[row[0] as usize..row[1] as usize],
            row[4] == 1,
            value.as_bytes(),
            &mut spans,
            &mut message,
        )
        .unwrap();
        let count = u32::try_from(reply & 0xffff_ffff).unwrap();
        if count == 3 {
            message.truncate((reply >> 32) as usize);
            return Err(LowerError {
                id: "lower-attr-value",
                message: String::from_utf8(message).unwrap(),
                span: attr.span,
            });
        }
        if count == 0 {
            return Ok(());
        }
        assert!(count <= 2);
        let bit = u32::try_from(reply >> 32).unwrap();
        let target = StyleId::from_bit(bit).unwrap();
        let mut replies = Vec::new();
        let mut errors: Vec<Option<LowerError>> = Vec::new();
        let scopes = [scope];
        let shapes = [&self.types.shapes];
        loop {
            let mut action = [0; 4];
            match cl_ffi::cl_part_colors_style(
                value.as_bytes(),
                &spans[..count as usize * 2],
                bit,
                0,
                0,
                0,
                0,
                &replies,
                &mut action,
            )
            .unwrap()
            {
                0 => return Ok(()),
                1 => return Err(errors.swap_remove(action[0] as usize).unwrap()),
                3 => {}
                _ => panic!("invalid color check"),
            }
            let request = Attr {
                name: "color".into(),
                value: Expr::Str(
                    value[action[0] as usize..action[1] as usize].to_owned(),
                    span,
                ),
                written: row[5] != 0,
                span: attr.span,
            };
            let result = crate::values::check_style_value(
                &self.cx,
                &request,
                &[target],
                &Ty::String,
                &[],
                scopes[action[2] as usize],
                shapes[action[3] as usize],
            );
            replies.push(result.is_ok() as u8);
            errors.push(result.err());
        }
    }
}
