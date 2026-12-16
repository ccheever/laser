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
        let (literal, value, span) = match &attr.value {
            Expr::Str(text, span) => (true, text.as_str(), *span),
            _ => (false, "", attr.span),
        };
        let mut message = vec![0; 128 + attr.name.len()];
        let mut spans = [0; 4];
        let reply = cl_ffi::cl_part_colors_check_part_colors(
            property.as_bytes(),
            attr.name.as_bytes(),
            literal,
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
        let target = StyleId::from_bit(u32::try_from(reply >> 32).unwrap()).unwrap();
        for component in project(value, spans, count) {
            let request = Attr {
                name: "color".into(),
                value: Expr::Str(component.to_owned(), span),
                ..attr.clone()
            };
            self.check_style(&request, &[target], &Ty::String, &[], scope)?;
        }
        Ok(())
    }
}
