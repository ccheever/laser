use crate::{LowerError, Lowerer};
use contract_syntax::{Expr, File};
impl Lowerer<'_> {
    pub(crate) fn declare_color_profiles(
        &mut self,
        file: &File,
    ) -> exact_kernel_style::style::profiled::DeclarationScope {
        let mut buf = [0; 32];
        let n = asset_ffi::cl_assets_default_intent(&mut buf).unwrap();
        let default = std::str::from_utf8(&buf[..n as usize]).unwrap();
        let mut declarations = vec![];
        for p in &file.color_profiles {
            // Every exact comparison is at most 21 bytes. A cut through
            // a Unicode scalar still leaves at least 29 bytes.
            fn prefix(s: &str) -> &str {
                &s[..s.floor_char_boundary(32)]
            }
            let mut state = [0; 3];
            let mut remaining = p.attrs.as_slice();
            loop {
                let (page, rest) = remaining.split_at(remaining.len().min(128));
                let mut attrs = Vec::new();
                let mut text = String::new();
                for a in page {
                    text.push_str(prefix(&a.name));
                    attrs.push(u32::try_from(text.len()).unwrap());
                    if let Expr::Str(x, _) = &a.value {
                        text.push_str(prefix(x));
                    }
                    attrs.extend([
                        u32::try_from(text.len()).unwrap(),
                        u32::from(matches!(a.value, Expr::Str(..))),
                    ]);
                }
                let mut result = [0; 129];
                let n = asset_ffi::cl_declare_color_profiles(
                    text.as_bytes(),
                    &attrs,
                    rest.is_empty(),
                    &mut state,
                    &mut result,
                )
                .unwrap();
                for &i in &result[..n as usize] {
                    let (attr, span) = page
                        .get(i as usize)
                        .map_or(("", p.span), |a| (&*a.name, a.span));
                    // Ask K for a template. Insert caller-owned strings
                    // after splitting, so embedded NULs stay literal.
                    let mut dst = [0; 256];
                    let len =
                        asset_ffi::cl_color_profile_error(&[0], &[0], i == u32::MAX, &mut dst)
                            .unwrap();
                    let mut parts = dst[..len as usize].split(|b| *b == 0);
                    let mut message = parts.next().unwrap().to_vec();
                    for (literal, value) in parts.zip([p.name.as_str(), attr]) {
                        message.extend_from_slice(value.as_bytes());
                        message.extend_from_slice(literal);
                    }
                    self.errors.push(LowerError {
                        id: "lower-color-profile",
                        message: String::from_utf8(message).unwrap(),
                        span,
                    });
                }
                if rest.is_empty() {
                    break;
                }
                remaining = rest;
            }
            let value = |id: u64| {
                let i = usize::try_from(id.checked_sub(1)?).unwrap();
                match &p.attrs[i].value {
                    Expr::Str(x, _) => Some(x.as_str()),
                    _ => unreachable!(),
                }
            };
            if let Some(source) = value(state[0]) {
                let intent = value(state[1]).unwrap_or(default);
                self.b.color_profile(&p.name, source, intent);
                declarations.push((p.name.as_str(), source, intent));
            }
        }
        exact_kernel_style::style::profiled::declarations(declarations.into_iter())
    }
}
