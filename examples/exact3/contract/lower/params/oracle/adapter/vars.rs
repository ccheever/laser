pub fn whole_var(text: &str) -> Option<(String, bool)> {
    let mut v = [0; 3];
    match cl_ffi::cl_var_tokens_whole_var(text.as_bytes(), &mut v).unwrap() {
        0 => Some((text[v[0] as usize..v[1] as usize].to_string(), v[2] != 0)),
        1 => None,
        _ => unreachable!(),
    }
}
pub(crate) fn host_property(name: &str) -> bool {
    cl_ffi::cl_var_tokens_host_property(name.as_bytes()).unwrap()
}
pub(crate) fn reads_owner(text: &str) -> bool {
    cl_ffi::cl_var_tokens_reads_owner(text.as_bytes()).unwrap()
}
fn text(
    text: &str,
    tokens: &Tokens,
    hole: bool,
    quote: &mut Option<char>,
) -> Result<Option<(String, Vec<String>)>, Why> {
    {
        let mut meta = [0; 6];
        let status = cl_ffi::cl_var_tokens_rewrite(
            text.as_bytes(),
            &[],
            cl_ffi::flags((hole, !tokens.parsed), *quote),
            &mut [],
            &mut meta,
        )
        .unwrap();
        if status == 0 {
            *quote = cl_ffi::quote(meta[0]);
            return Ok(None);
        }
    }
    let names = cl_ffi::pairs(tokens.names.iter().map(|(k, _)| (k.as_str(), "")));
    let mut dst = vec![0; text.len()];
    let mut meta = vec![0; 6 + text.len()];
    let status = cl_ffi::cl_var_tokens_rewrite(
        text.as_bytes(),
        &names,
        cl_ffi::flags((hole, !tokens.parsed), *quote),
        &mut dst,
        &mut meta,
    )
    .unwrap();
    *quote = cl_ffi::quote(meta[0]);
    match status {
        0 => Ok(None),
        1 => {
            let f = meta[6..6 + meta[5] as usize * 2]
                .chunks_exact(2)
                .map(|p| text[p[0] as usize..p[1] as usize].to_string())
                .collect();
            Ok(Some((cl_ffi::string(dst, meta[1]), f)))
        }
        2 => Err(Why::Unnamed),
        3 => Err(Why::Computed),
        4 | 5 => Err(Why::Unknown(
            text[meta[2] as usize..meta[3] as usize].to_string(),
            status == 5,
        )),
        _ => unreachable!(),
    }
}

pub fn fallback_warning(fallbacks: &[(Span, String)]) -> Option<LowerError> {
    let first = fallbacks.first();
    let call = first.map_or("", |(_, c)| c.as_str());
    let mut dst = vec![0; 3 * call.len() + 256];
    let n = cl_ffi::cl_var_tokens_fallback_warning(
        call.as_bytes(),
        fallbacks.len().try_into().unwrap(),
        &mut dst,
    )
    .unwrap();
    (n != 0).then(|| LowerError {
        id: "forma-var-fallback",
        span: first.unwrap().0,
        message: cl_ffi::string(dst, n),
    })
}

fn completed(parts: &mut Vec<TemplatePart>, tokens: &Tokens) -> bool {
    let data = cl_ffi::pairs(parts.iter().map(|p| match p {
        TemplatePart::Text(t) => ("t", t.as_str()),
        TemplatePart::Expr(_) => ("e", ""),
    }));
    let names = cl_ffi::pairs(tokens.names.iter().map(|(s, _)| (s.as_str(), "")));
    let mut rows = vec![0; parts.len() * 3];
    let n = cl_ffi::cl_var_tokens_completed(&data, &names, &mut rows).unwrap();
    if n == 0 {
        return false;
    }
    *parts = rows[..3 * (n - 1) as usize]
        .chunks_exact(3)
        .map(|p| match &parts[p[0] as usize] {
            TemplatePart::Text(t) => {
                TemplatePart::Text(t[p[1] as usize..p[2] as usize].to_string())
            }
            e => e.clone(),
        })
        .collect();
    true
}

fn call_name(call: &str) -> &str {
    let range = cl_ffi::cl_var_tokens_call_name(call.as_bytes()).unwrap();
    &call[range as u32 as usize..(range >> 32) as usize]
}
