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
            let mut state = [0; 3];
            let mut remaining = p.attrs.as_slice();
            loop {
                let (page, rest) = remaining.split_at(remaining.len().min(128));
                let mut d = crate::asset_document::Document::default();
                d.attributes(page, Some((&p.name, p.span)));
                let mut data = vec![0; d.text.len()];
                let mut attrs = vec![0; page.len() * 3];
                let mut sites = vec![0; page.len() * 2];
                let count = asset_ffi::cl_assets_syntax_attrs(
                    &d.rows, &d.cells, &d.ranges, &d.kinds, &d.edges, &d.text, 14, &mut data,
                    &mut attrs, &mut sites,
                )
                .unwrap();
                assert_ne!(count, u32::MAX);
                attrs.truncate(count as usize * 3);
                data.truncate(attrs.last_chunk::<3>().map_or(0, |r| r[1] as usize));
                let mut result = [0; 129];
                let n = asset_ffi::cl_declare_color_profiles(
                    &data,
                    &attrs,
                    rest.is_empty(),
                    &mut state,
                    &mut result,
                )
                .unwrap();
                for &i in &result[..n as usize] {
                    let (attr, span) = if i == u32::MAX {
                        let mut owner = [0; 2];
                        let mut name = [0; 32];
                        let n = asset_ffi::cl_assets_declarations(
                            &d.rows,
                            &d.cells,
                            &d.ranges,
                            &d.kinds,
                            &d.edges,
                            &d.text,
                            14,
                            &mut name,
                            &mut [0],
                            &mut owner,
                        )
                        .unwrap();
                        assert_eq!(n, 1);
                        ("", d.site(owner[0], owner[1]))
                    } else {
                        let i = i as usize;
                        (
                            page[i].name.as_str(),
                            d.site(sites[i * 2], sites[i * 2 + 1]),
                        )
                    };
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
            let strings = [
                p.name.as_str(),
                value(state[0]).unwrap_or(""),
                value(state[1]).unwrap_or(""),
                default,
            ];
            // Limit the transaction's byte loan. Larger values stay in the
            // owner's string pool and travel by handle, including on wasm32.
            let wide = strings
                .iter()
                .fold(0usize, |n, s| n.saturating_add(s.len()))
                > 65536;
            let loan = |i: usize| if wide { &[][..] } else { strings[i].as_bytes() };
            let mut handles = [0; 3];
            let status = asset_ffi::cl_assets_plan_profile(
                &state,
                wide,
                loan(0),
                loan(1),
                loan(2),
                loan(3),
                &mut handles,
            )
            .unwrap();
            match status {
                0 => continue,
                1 => {
                    let [name, source, intent] = handles.map(|id| strings[id as usize]);
                    self.b.color_profile(name, source, intent);
                    declarations.push((name, source, intent));
                }
                _ => unreachable!("invalid profile loan"),
            }
        }
        exact_kernel_style::style::profiled::declarations(declarations.into_iter())
    }
}
