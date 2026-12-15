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
            let mut attrs = vec![];
            let mut text = String::new();
            for a in &p.attrs {
                text.push_str(&a.name);
                attrs.push(u32::try_from(text.len()).expect("asset offset exceeds u32"));
                if let Expr::Str(s, _) = &a.value {
                    text.push_str(s);
                }
                attrs.extend([
                    u32::try_from(text.len()).expect("asset offset exceeds u32"),
                    u32::from(matches!(a.value, Expr::Str(..))),
                ]);
            }
            let mut result = vec![0; p.attrs.len() + 3];
            let n =
                asset_ffi::cl_declare_color_profiles(text.as_bytes(), &attrs, &mut result).unwrap();
            for &i in &result[2..2 + n as usize] {
                let (attr, span) = p
                    .attrs
                    .get(i as usize)
                    .map_or(("", p.span), |a| (&*a.name, a.span));
                let mut dst = vec![0; attr.len() + p.name.len() + 256];
                let len = asset_ffi::cl_color_profile_error(
                    p.name.as_bytes(),
                    attr.as_bytes(),
                    i == u32::MAX,
                    &mut dst,
                )
                .unwrap();
                dst.truncate(len as usize);
                self.errors.push(LowerError {
                    id: "lower-color-profile",
                    message: String::from_utf8(dst).unwrap(),
                    span,
                });
            }
            let value = |i: u32| {
                p.attrs.get(i as usize).map(|a| match &a.value {
                    Expr::Str(x, _) => x.as_str(),
                    _ => unreachable!(),
                })
            };
            if let Some(source) = value(result[0]) {
                let intent = value(result[1]).unwrap_or(default);
                self.b.color_profile(&p.name, source, intent);
                declarations.push((p.name.as_str(), source, intent));
            }
        }
        exact_kernel_style::style::profiled::declarations(declarations.into_iter())
    }
}
