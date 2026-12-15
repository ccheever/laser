use crate::pack::Pack;
#[cfg(test)]
fn origin(url: &str) -> Result<String, String> {
    grant(url, false)
}
#[cfg(test)]
fn grant(url: &str, serving: bool) -> Result<String, String> {
    let mut dst = vec![0; url.len() + 256];
    let r = cl_ffi::cl_sources_grant(url.as_bytes(), serving, &mut dst).unwrap();
    let value = String::from_utf8(dst[..(r & 0xffff_ffff) as usize].to_vec()).unwrap();
    match r >> 32 {
        0 => Ok(value),
        1 => Err(value),
        _ => unreachable!(),
    }
}
#[cfg(test)]
fn pointer_ok(p: &str) -> bool {
    cl_ffi::cl_sources_pointer_ok(p.as_bytes()).unwrap()
}
#[cfg(test)]
fn expressions(s: &str) -> Result<Vec<&str>, String> {
    let mut dst = vec![0; s.len()];
    let r = cl_ffi::cl_sources_expressions(s.as_bytes(), &mut dst).unwrap();
    match r >> 32 {
        0 => Ok(dst[..(r & 0xffff_ffff) as usize]
            .chunks_exact(2)
            .map(|p| &s[p[0] as usize..(p[0] + p[1]) as usize])
            .collect()),
        1 => Err("a `{` opens an expression that never closes".into()),
        2 => Err("a `}` closes no expression".into()),
        _ => unreachable!(),
    }
}
/// Borrow every kept secret and the span of its header.
pub fn header_secrets(decl: &SourceDecl) -> impl Iterator<Item = (&str, Span)> {
    let mut p = Pack::default();
    p.lines(decl);
    let mut dst = vec![0; p.data.len()];
    let n = cl_ffi::cl_header_secrets(&p.data, &p.rows, &mut dst).unwrap();
    dst[..n as usize]
        .chunks_exact(3)
        .map(|r| {
            let line = &decl.lines[r[0] as usize];
            let at = r[1] - p.rows[r[0] as usize * 16 + 8];
            let (Bare(s) | Quoted(s)) = &line.words[1] else {
                unreachable!()
            };
            (&s[at as usize..(at + r[2]) as usize], line.span)
        })
        .collect::<Vec<_>>()
        .into_iter()
}
/// Find the first use of a source in lexical statement order.
pub fn send_using(body: &[Stmt], name: &str, commands: bool) -> Option<Span> {
    let mut p = Pack::default();
    p.statements(body);
    let hit = cl_ffi::cl_send_using(&p.data, &p.rows, name.as_bytes(), commands).unwrap();
    p.spans.get(hit as usize).copied()
}

fn diagnostic(reason: u32) -> &'static str {
    // LowerError borrows a static ID. Intern the K output in the Rust ABI's vocabulary.
    const IDS: &[&str] = &[
        "lower-collection-next-parallel",
        "source-remote-https",
        "lower-collection-max-pages",
        "lower-collection-next-method",
        "lower-collection-next-pointer",
        "lower-collection-next-overlap",
        "lower-collection-next-query",
        "lower-collection-next-offset",
        "lower-collection-next",
        "source-line",
    ];
    let mut dst = [0; 64];
    let n = cl_ffi::cl_sources_request_id(reason, &mut dst).unwrap();
    IDS.iter()
        .copied()
        .find(|id| id.as_bytes() == &dst[..n as usize])
        .unwrap()
}
pub(crate) fn check(decl: &SourceDecl, params: &[Ty]) -> Result<Fetch, Vec<LowerError>> {
    let mut p = Pack::default();
    p.lines(decl);
    let at = p.rows.len();
    p.params(decl, params);
    let (lines, signature) = p.rows.split_at(at);
    let mut origin = vec![0; p.data.len() + 256];
    let mut row = vec![0; 16 + decl.lines.len()];
    let mut errors = vec![0; 4 * (decl.lines.len() * 2 + 8)];
    let count = cl_ffi::cl_sources_check(
        &p.data,
        lines,
        signature,
        decl.profile == SourceProfile::RemoteX3rs,
        &mut origin,
        &mut row,
        &mut errors,
    )
    .unwrap();
    if count != 0 {
        let mut msg = vec![0; 512 + 2 * p.data.len() + decl.name.len() + 4 * params.len()];
        return Err(errors[..count as usize * 4]
            .chunks_exact(4)
            .map(|issue| {
                let n = cl_ffi::cl_sources_request_message(
                    &p.data,
                    lines,
                    signature,
                    decl.name.as_bytes(),
                    &origin,
                    issue,
                    &mut msg,
                )
                .unwrap();
                fail(
                    diagnostic(issue[0]),
                    std::str::from_utf8(&msg[..n as usize]).unwrap().into(),
                    decl.lines
                        .get(issue[1] as usize)
                        .map_or(decl.span, |l| l.span),
                )
            })
            .collect());
    }
    let text = |a: u32, b: u32| {
        std::str::from_utf8(&p.data[a as usize..(a + b) as usize])
            .unwrap()
            .to_string()
    };
    let part = |i: usize| text(row[i], row[i + 1]);
    let word = |i: u32, j: usize| {
        let a = i as usize * 16 + 5 + j * 3;
        text(lines[a], lines[a + 1])
    };
    let mut headers: Vec<_> = row[16..16 + row[15] as usize]
        .iter()
        .map(|&i| (word(i, 0), word(i, 1)))
        .collect();
    if row[14] != 0 {
        headers.push(("Accept".into(), "application/vnd.exact.x3rs+bin".into()))
    }
    let paging = (row[9] != 0).then(|| {
        Paging::new(
            row[10].try_into().unwrap(),
            (row[9] == 2).then(|| (word(row[11], 1), word(row[11], 3))),
        )
    });
    Ok(Fetch {
        method: METHODS[(row[0] - 1) as usize].into(),
        url: part(2),
        origin: std::str::from_utf8(&origin[..row[8] as usize])
            .unwrap()
            .into(),
        params: decl.params.iter().map(|p| p.name.clone()).collect(),
        headers,
        body: ["", "json", "graphql"][row[1] as usize],
        document: part(4),
        pointer: part(6),
        paging,
        secret: (row[12] != u32::MAX).then(|| part(12)),
    })
}

impl crate::Lowerer<'_> {
    pub(crate) fn declared_sources(
        &mut self,
        file: &contract_syntax::File,
        sources: &mut Signatures,
    ) -> Result<BTreeMap<String, Fetch>, Vec<LowerError>> {
        let mut errors = vec![];
        let mut published = BTreeMap::new();
        for decl in &file.sources {
            let name = &decl.name;
            let resolve = |t: &contract_syntax::TypeExpr| {
                self.types
                    .shapes
                    .resolve(t)
                    .map_err(|e| fail(e.id, e.message, e.span))
            };
            let typed: Vec<_> = decl
                .params
                .iter()
                .map(|p| u8::from(p.ty.is_some()))
                .collect();
            let missing = cl_ffi::cl_sources_untyped(&typed).unwrap();
            let parsed = decl
                .params
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    if i == missing as usize {
                        panic!("a source's parameter is typed");
                    }
                    resolve(p.ty.as_ref().unwrap())
                })
                .collect::<Result<Vec<_>, _>>();
            let (params, shape) = match (parsed, resolve(&decl.shape)) {
                (Ok(p), Ok(t)) => (p, t),
                (Err(e), _) | (_, Err(e)) => {
                    errors.push(e);
                    continue;
                }
            };
            let mut attach = [0];
            let native =
                crate::pack::index(file.modules.iter().map(|m| m.name.as_str()), name).is_some();
            let owner = cl_ffi::cl_declared_sources(
                name.as_bytes(),
                native,
                false,
                false,
                false,
                u32::MAX,
                0,
                0,
                &[],
                false,
                &mut attach,
            )
            .unwrap();
            if owner != 4 {
                errors.push(fail(
                    "source-declared-taken",
                    link_error(owner, name, &[], &[]),
                    decl.span,
                ));
                continue;
            }
            let mut fetch = match check(decl, &params) {
                Ok(f) => f,
                Err(es) => {
                    errors.extend(es);
                    continue;
                }
            };
            let Some((used, answers)) = sources.get(name) else {
                continue;
            };
            let mut sites = Vec::new();
            if fetch.paging.is_some() {
                for r in file.components.iter().flat_map(|c| &c.resources) {
                    sites.push((&r.source, r.span));
                    if let Some(p) = &r.placeholder {
                        sites.push((&p.source, p.span))
                    }
                }
                for a in file.components.iter().flat_map(|c| &c.actions) {
                    if let Some(span) = send_using(&a.body, name, false) {
                        sites.push((name, span))
                    }
                }
            }
            let single = crate::pack::index(sites.iter().map(|(s, _)| s.as_str()), name);
            let mut pairs = Vec::new();
            for (a, b) in used.iter().zip(&params) {
                pairs.extend([
                    crate::pack::ty(a),
                    crate::pack::ty(b),
                    (a.unify(b).as_ref() == Some(b)) as u32,
                ]);
            }
            let serves = self.origin.as_ref().is_some_and(|o| o.serves(name));
            let status = cl_ffi::cl_declared_sources(
                name.as_bytes(),
                native,
                true,
                fetch.paging.is_some(),
                serves,
                single.map_or(u32::MAX, crate::pack::count),
                crate::pack::count(used.len()),
                crate::pack::count(params.len()),
                &pairs,
                answers == &shape,
                &mut attach,
            )
            .unwrap();
            if attach[0] != 0 {
                self.origin
                    .as_mut()
                    .unwrap()
                    .set_paging(fetch.paging.take().unwrap());
            }
            match status {
                5 => errors.push(fail(
                    "lower-source-paged-resource",
                    link_error(status, name, &[], &[]),
                    single.map_or(decl.span, |i| sites[i].1),
                )),
                6 => {
                    let declared = params.iter().chain([&shape]).collect::<Vec<_>>();
                    let actual = used.iter().chain([answers]).collect::<Vec<_>>();
                    errors.push(fail(
                        "type-source-declared",
                        link_error(status, name, &declared, &actual),
                        decl.span,
                    ))
                }
                0 => {
                    sources.insert(name.clone(), (params, shape));
                    published.insert(name.clone(), fetch);
                }
                _ => unreachable!(),
            }
        }
        if errors.is_empty() {
            Ok(published)
        } else {
            Err(errors)
        }
    }
}

fn link_error(reason: u32, name: &str, declared: &[&Ty], used: &[&Ty]) -> String {
    let mut p = Pack::default();
    for t in declared.iter().chain(used) {
        let range = p.text(&t.to_string());
        p.rows.extend(range);
    }
    let mut dst = vec![0; 256 + name.len() + p.data.len() + p.rows.len()];
    let n = cl_ffi::cl_sources_link_message(
        reason,
        name.as_bytes(),
        &p.data,
        &p.rows,
        crate::pack::count(declared.len().checked_mul(2).unwrap()),
        &mut dst,
    )
    .unwrap();
    std::str::from_utf8(&dst[..n as usize]).unwrap().into()
}
