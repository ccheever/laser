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
    let mut slots = vec![0; 5 * (2 * params.len() + 1)];
    let mut lengths = vec![0; params.len()];
    let mut dst = vec![0; message.len()];
    loop {
        let n = cl_ffi::cl_params_shown(
            message.as_bytes(),
            &names,
            &mut slots,
            &mut lengths,
            &mut dst,
        )
        .unwrap();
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
pub fn declared(params: &[ParamToken]) -> (Vec<LowerError>, Vec<usize>) {
    let (mut errors, mut unkinded) = (vec![], vec![]);
    for (i, t) in params.iter().enumerate() {
        let p = &t.param;
        let values: Vec<_> = p.attrs.iter().map(|a| a.value.text()).collect();
        let data = cl_ffi::pairs(
            p.attrs
                .iter()
                .zip(&values)
                .map(|(a, v)| (a.name.as_str(), v.as_str())),
        );
        let mut dst = vec![0; 1024 + 5 * t.full.len() + data.len() + 2 * p.kind.len()];
        let mut rows = [0; 10];
        let n = cl_ffi::cl_params_declared(
            t.full.as_bytes(),
            p.kind.as_bytes(),
            &data,
            &mut rows,
            &mut dst,
        )
        .unwrap();
        let mut pos = 0;
        for r in rows[..2 * n as usize].chunks_exact(2) {
            let id = match r[0] {
                1 => {
                    unkinded.push(i);
                    "forma-param-kind"
                }
                2 => "forma-param-control",
                3 => "forma-param-range",
                4 => "forma-param-step",
                5 => "forma-param-priority",
                _ => unreachable!(),
            };
            let message = String::from_utf8(dst[pos..r[1] as usize].to_vec()).unwrap();
            errors.push(LowerError {
                id,
                message,
                span: p.span,
            });
            pos = r[1] as usize;
        }
    }
    (errors, unkinded)
}
pub fn identities(file: &File) -> Vec<String> {
    let data = cl_ffi::pairs(
        file.components
            .iter()
            .map(|c| (c.name.as_str(), c.params.identity.as_deref().unwrap_or(""))),
    );
    let present: Vec<u32> = file
        .components
        .iter()
        .map(|c| c.params.identity.is_some() as u32)
        .collect();
    let mut ids = vec![0; 2 * present.len()];
    assert_eq!(
        cl_ffi::cl_params_identities(&data, &present, &mut ids).unwrap(),
        0
    );
    ids.chunks_exact(2)
        .map(|p| String::from_utf8(data[p[0] as usize..p[1] as usize].to_vec()).unwrap())
        .collect()
}

pub fn tokens(file: &File) -> Vec<ParamToken> {
    let ids = identities(file);
    let params: Vec<_> = file
        .components
        .iter()
        .zip(&ids)
        .flat_map(|(c, id)| c.params.list.iter().map(move |p| (c, id, p)))
        .collect();
    let data = cl_ffi::pairs(
        params
            .iter()
            .map(|(_, id, p)| (id.as_str(), p.name.as_str())),
    );
    let mut rows = vec![0; params.len() * 5];
    let mut dst = vec![0; data.len() * 2 + params.len() * 18];
    let n = cl_ffi::cl_params_tokens(&data, &mut rows, &mut dst).unwrap();
    assert_eq!(n as usize, params.len());
    let mut result: Vec<_> = params
        .iter()
        .zip(rows.chunks_exact(5))
        .map(|((c, id, p), r)| ParamToken {
            identity: (*id).clone(),
            token: String::from_utf8(dst[r[2] as usize..r[3] as usize].to_vec()).unwrap(),
            full: String::from_utf8(dst[r[3] as usize..r[4] as usize].to_vec()).unwrap(),
            param: (*p).clone(),
            package: c.params.package.clone(),
            root: c.params.root.clone(),
        })
        .collect();
    result.extend(
        file.design
            .iter()
            .chain(&file.package_designs)
            .flat_map(|d| design_tokens(d).0),
    );
    result
}

pub fn folds(
    params: &[ParamToken],
    components: &[String],
    file: Option<&str>,
) -> exact_forma::params::Params {
    exact_forma::params::Params {
        list: params
            .iter()
            .map(|p| exact_forma::params::Param {
                token: p.token.clone(),
                full: p.full.clone(),
                kind: p.param.kind.clone(),
                default: p.param.default.clone(),
                from_design: cl_ffi::cl_params_folds(
                    p.identity.as_bytes(),
                    file.unwrap_or_default().as_bytes(),
                    p.package.is_some(),
                    file.is_some(),
                )
                .unwrap(),
            })
            .collect(),
        components: components.to_vec(),
        joined: Vec::new(),
        joined_icons: Vec::new(),
    }
}
