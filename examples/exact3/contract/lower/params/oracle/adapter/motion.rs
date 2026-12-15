fn row(name: &str) -> bool {
    cl_ffi::cl_motion_is_row(name.as_bytes()).unwrap()
}
fn text(
    text: &str,
    tokens: &[(String, String)],
    glued: (bool, bool),
    quote: &mut Option<char>,
) -> Option<(String, Vec<String>)> {
    let data = cl_ffi::pairs(tokens.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    let mut dst = vec![0; text.len()];
    let mut site = vec![0; tokens.len() + 1];
    loop {
        let code = cl_ffi::cl_motion_text(
            text.as_bytes(),
            &data,
            cl_ffi::flags(glued, *quote),
            &mut dst,
            &mut site,
        )
        .unwrap();
        if code == u64::MAX {
            dst.resize(dst.len() * 2 + 1, 0);
            continue;
        }
        *quote = cl_ffi::quote(site[0]);
        if code == 0 {
            return None;
        }
        let names = site[1..1 + (code >> 32) as usize]
            .iter()
            .map(|&offset| {
                let pair = &data[offset as usize..];
                let n = u32::from_le_bytes(pair[..4].try_into().unwrap()) as usize;
                String::from_utf8(pair[8..8 + n].to_vec()).unwrap()
            })
            .collect();
        return Some((cl_ffi::string(dst, code as u32), names));
    }
}

pub(crate) fn layout_property_refusal(property: &str, supported: &str) -> Option<String> {
    let mut dst = vec![0; 1024 + supported.len()];
    let n = cl_ffi::cl_motion_layout_property_refusal(
        property.as_bytes(),
        supported.as_bytes(),
        &mut dst,
    )
    .unwrap();
    (n != 0).then(|| cl_ffi::string(dst, n))
}

pub(crate) fn folded(name: &str, value: &str, tokens: &[(String, String)]) -> Option<String> {
    let data = cl_ffi::pairs(tokens.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    let mut dst = vec![0; value.len()];
    let mut site = vec![0; tokens.len() + 1];
    loop {
        let code = cl_ffi::cl_motion_folded(
            name.as_bytes(),
            value.as_bytes(),
            &data,
            &mut dst,
            &mut site,
        )
        .unwrap();
        if code != u64::MAX {
            return (code != 0).then(|| cl_ffi::string(dst, code as u32));
        }
        dst.resize(2 * dst.len() + 1, 0);
    }
}

pub(crate) fn helper_literal(e: &Expr, tokens: &[(String, String)]) -> Option<Expr> {
    let (kind, value) = match e {
        Expr::Str(s, _) => (1, s.as_bytes()),
        Expr::Template(..) => (2, &[][..]),
        _ => (0, &[][..]),
    };
    let data = cl_ffi::pairs(tokens.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    let mut dst = vec![0; value.len()];
    let mut site = vec![0; 1 + tokens.len()];
    loop {
        let action =
            cl_ffi::cl_motion_helper_literal(kind, value, &data, &mut dst, &mut site).unwrap();
        match action {
            u64::MAX => dst.resize(2 * dst.len() + 1, 0),
            0 => return None,
            1 => {
                let mut out = e.clone();
                let mut sites = Vec::new();
                rewrite(&mut out, tokens, &mut sites);
                return (!sites.is_empty()).then_some(out);
            }
            _ => {
                let Expr::Str(_, span) = e else {
                    unreachable!()
                };
                return Some(Expr::Str(cl_ffi::string(dst, action as u32), *span));
            }
        }
    }
}
