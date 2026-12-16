impl CodecSpec {
    pub(crate) fn from_plan(plan: &Plan) -> Self {
        let p = pack_plan(plan, None);
        let bytes = output(|dst| k::web_route_codec_read(&p.0, dst));
        let mut spec = Self::default();
        let mut stream = rows(&bytes).peekable();
        while let Some((tag, x, y, z, a, b, marker)) = stream.next() {
            match tag {
                0 => {
                    spec.has_splits = x != 0;
                    spec.has_open_window = y != 0
                }
                1 => spec.routes.push(RouteSpec {
                    name: a.into(),
                    pattern: b.into(),
                    parent: if marker.is_empty() {
                        y.checked_sub(1).map(|p| p as u32)
                    } else {
                        Some(u32::MAX)
                    },
                    tab: z & 1 != 0,
                    notfound: z & 2 != 0,
                    presentation: exact_plan::RoutePresentation::from_wire(((z >> 2) & 3) as u8)
                        .unwrap(),
                    path_params: vec![],
                    query_params: vec![],
                    static_pages: (z & 16 != 0).then(Vec::new),
                }),
                2 | 3 => {
                    let ty = match y {
                        0 => ParamType::Text,
                        1 => ParamType::SafeUint,
                        2 => ParamType::SafeInt,
                        3 => ParamType::Bool,
                        4 => ParamType::Enum(
                            std::iter::from_fn(|| {
                                stream.next_if(|r| r.0 == 13).map(|r| r.4.into())
                            })
                            .collect(),
                        ),
                        _ => unreachable!(),
                    };
                    let r = &mut spec.routes[x];
                    let items = if tag == 2 {
                        &mut r.path_params
                    } else {
                        &mut r.query_params
                    };
                    items.push(ParamSpec {
                        name: a.into(),
                        ty,
                        required: z & 1 != 0,
                        identity: z & 2 != 0,
                        default_value: b.into(),
                    });
                }
                4 => spec.shared_queries.push(a.into()),
                5 => spec.identity_queries.push(a.into()),
                6 => spec.redirects.push(StaticRedirect {
                    from_pattern: a.into(),
                    to_route: b.into(),
                    param_map: vec![],
                    status: y as u16,
                }),
                9 => spec.routes[x].static_pages.as_mut().unwrap().push(a.into()),
                11 => spec.redirects[x].param_map.push((a.into(), b.into())),
                12 => spec.guards.push(SyncGuard {
                    route: a.into(),
                    allow: GuardExpr::StateSlot { slot: x },
                    redirect_to: b.into(),
                    status: y as u16,
                }),
                _ => unreachable!(),
            }
        }
        spec
    }
    fn names(&self, mode: u32) -> Vec<String> {
        let d = pack_spec(self).0;
        spans(&d, mode)
            .into_iter()
            .map(|r| std::str::from_utf8(&d[r]).unwrap().into())
            .collect()
    }
    pub(crate) fn param_names(&self) -> Vec<String> {
        self.names(0)
    }
    pub(crate) fn all_query_names(&self) -> Vec<String> {
        self.names(1)
    }
    fn bits(&self) -> i64 {
        k::web_routespec_features(&pack_spec(self).0, 0).unwrap()
    }
    pub(crate) fn has_route_scoped_queries(&self) -> bool {
        self.bits() & 2 != 0
    }
    pub(crate) fn has_typed_params(&self) -> bool {
        self.bits() & 4 != 0
    }
    pub(crate) fn needs_encoder(&self) -> bool {
        self.bits() & 1 != 0
    }
}

pub(crate) fn plan_needs_encoder(plan: &Plan) -> bool {
    k::web_routespec_features(&pack_plan(plan, None).0, 1).unwrap() & 1 != 0
}

#[cfg(test)]
impl GuardExpr {
    fn emit_js(&self) -> String {
        let d = pack_expr(self).0;
        script(&d, |buf, dst| k::web_routespec_guard_expr(&d, buf, dst))
    }
}

pub(crate) fn split_parts(pattern: &str, notfound: bool) -> Vec<&str> {
    let mut spans = vec![0; 2 * (pattern.len() + 1)];
    let n = k::web_routespec_split(pattern.as_bytes(), notfound as u8, &mut spans).unwrap();
    spans[..2 * n as usize]
        .chunks_exact(2)
        .map(|s| &pattern[s[0] as usize..(s[0] + s[1]) as usize])
        .collect()
}

pub(crate) fn emit_guards(plan: &Plan, reached: &[u32]) -> Result<String, String> {
    let d = pack_plan(plan, Some(reached)).0;
    let mut span = [0; 2];
    match k::web_routespec_guard_failure(&d, &mut span).unwrap() {
        0 => Ok(script(&d, |buf, dst| k::web_routespec_guards(&d, buf, dst))),
        1 => Err(
            String::from_utf8(d[span[0] as usize..(span[0] + span[1]) as usize].to_vec()).unwrap(),
        ),
        _ => panic!("bad guard input"),
    }
}

pub(crate) fn emit_for_plan(plan: &Plan) -> String {
    emit_codec(&CodecSpec::from_plan(plan))
}
pub(crate) fn emit_codec(spec: &CodecSpec) -> String {
    let d = pack_spec(spec).0;
    script(&d, |buf, dst| {
        k::web_route_codec_emit(&d, &mut vec![0; buf.len() * 16 + 128], buf, dst)
    })
}

#[cfg(test)]
#[path = "route_codec_tests.rs"]
mod tests;
