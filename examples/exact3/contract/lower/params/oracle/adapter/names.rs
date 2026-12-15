pub fn token_name(identity: &str, param: &str) -> String {
    let mut dst = vec![0; identity.len() + param.len() + 17];
    let len =
        cl_ffi::cl_params_token_name(identity.as_bytes(), param.as_bytes(), &mut dst).unwrap();
    String::from_utf8(dst[..len as usize].to_vec()).unwrap()
}
pub fn full_name(identity: &str, param: &str) -> String {
    let mut dst = vec![0; identity.len() + param.len() + 1];
    let len = cl_ffi::cl_params_full_name(identity.as_bytes(), param.as_bytes(), &mut dst).unwrap();
    String::from_utf8(dst[..len as usize].to_vec()).unwrap()
}
pub fn shown(message: &str, params: &[ParamToken]) -> String {
    let names = cl_ffi::pairs(params.iter().map(|p| (p.token.as_str(), p.full.as_str())));
    let mut dst = vec![0; message.len()];
    loop {
        let n = cl_ffi::cl_params_shown(message.as_bytes(), &names, &mut dst).unwrap();
        if n != u32::MAX {
            return cl_ffi::string(dst, n);
        }
        dst.resize(2 * dst.len() + 1, 0);
    }
}
pub fn collisions(params: &[ParamToken]) -> Vec<LowerError> {
    let ids = cl_ffi::pairs(params.iter().map(|p| (p.identity.as_str(), "")));
    let mut rows = vec![0; 4 * params.len()];
    let mut dst = vec![0; ids.len() + params.len() * 96];
    loop {
        let n = cl_ffi::cl_params_collisions(&ids, &mut rows, &mut dst).unwrap();
        if n != u32::MAX {
            return rows[..4 * n as usize]
                .chunks_exact(4)
                .map(|p| LowerError {
                    id: "forma-param-collision",
                    span: params[p[0] as usize].param.span,
                    message: String::from_utf8(dst[p[2] as usize..p[3] as usize].to_vec()).unwrap(),
                })
                .collect();
        }
        dst.resize(2 * dst.len() + 1, 0);
    }
}
pub fn number(v: &ParamValue) -> Option<f64> {
    let (tag, bits, text) = match v {
        ParamValue::Str(s) => (1, 0, s.as_str()),
        ParamValue::Number(n) => (0, n.to_bits(), ""),
    };
    let mut result = [0];
    match cl_ffi::cl_params_number(tag, bits, text.as_bytes(), &mut result).unwrap() {
        0 => Some(f64::from_bits(result[0])),
        1 => None,
        _ => unreachable!(),
    }
}

pub fn range(p: &ComponentParam) -> Option<Result<(f64, f64), String>> {
    let text = p.attr("range").map(ParamValue::text);
    let present = text.is_some();
    let text = text.unwrap_or_default();
    let mut values = [0; 3];
    let mut why = vec![0; 64 + text.len()];
    match cl_ffi::cl_params_range(present, text.as_bytes(), &mut values, &mut why).unwrap() {
        0 => Some(Ok((f64::from_bits(values[0]), f64::from_bits(values[1])))),
        1 => Some(Err(cl_ffi::string(why, values[2] as u32))),
        3 => None,
        _ => unreachable!(),
    }
}
