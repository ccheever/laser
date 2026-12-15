use exact_plan::{Plan, StrId};
#[derive(Clone)]
pub struct Wire(pub Vec<u32>);
impl Wire {
    fn push(&mut self, words: &[u32]) -> u32 {
        let id = self.0.len() as u32;
        self.0.extend(words);
        id
    }
    fn text(&mut self, s: &str) -> u32 {
        let id = self.push(&[s.len() as u32]);
        self.0.extend(s.bytes().map(u32::from));
        id
    }
    // Route rows can be added or removed through the public Table. Append a
    // relocated row section so existing plan string offsets remain valid.
    pub fn current(&self, table: &exact_route::Table) -> Self {
        let mut a = self.clone();
        let start = a.0.len();
        a.0[35] = start as u32;
        a.0.resize(start + table.routes.len() * 9, 0);
        let base = self.0[36] as usize;
        for i in 36..=41 {
            a.0[i] = a.0.len() as u32;
            if i < 41 {
                a.0.extend_from_slice(&self.0[self.0[i] as usize..self.0[i + 1] as usize]);
            }
        }
        debug_assert_eq!(a.0.len() - a.0[36] as usize, self.0[41] as usize - base);
        for (i, r) in table.routes.iter().enumerate() {
            let pages = r.allowed_values.as_ref().map_or(0, |xs| {
                let refs = xs.iter().map(|s| a.text(s)).collect::<Vec<_>>();
                let first = a.push(&[refs.len() as u32]);
                a.push(&refs);
                first
            });
            let row = [
                a.text(&r.name),
                a.text(&r.pattern),
                r.parent
                    .map_or(u32::MAX, |p| u32::try_from(p).unwrap_or(u32::MAX - 1)),
                r.tab as u32,
                r.notfound as u32,
                pages,
            ];
            a.0[start + i * 9..start + i * 9 + 6].copy_from_slice(&row);
        }
        a
    }
    pub fn plan(p: &Plan) -> Self {
        let mut a = Self(vec![0; 48]);
        let mut names = std::collections::BTreeMap::new();
        let mut text =
            |a: &mut Wire, id: StrId| *names.entry(id.0).or_insert_with(|| a.text(p.str(id)));
        let ty = 48;
        let field = ty + p.types.len() * 5;
        let routes = field + p.fields.len() * 2;
        let param = routes + p.routes.len() * 9;
        let query = param + p.route_params.len() * 7;
        let rd = query + p.query_params.len();
        let windows = rd + p.redirects.len() * 4;
        let splits = windows + p.route_windows.len() * 2;
        let end = splits + p.route_splits.len() * 3;
        a.0.resize(end, 0);
        a.0[32] = p.router.map_or(u32::MAX, |s| p.slot(s).ty.0);
        for (i, v) in [ty, field, routes, param, query, rd, windows, splits, end]
            .into_iter()
            .enumerate()
        {
            a.0[33 + i] = v as u32
        }
        for (i, t) in p.types.iter().enumerate() {
            let name = text(&mut a, t.name);
            a.0[ty + i * 5..ty + i * 5 + 5].copy_from_slice(&[
                t.kind as u32,
                name,
                t.elem.map_or(u32::MAX, |v| v.0),
                t.fields.start,
                t.fields.len,
            ]);
        }
        for (i, f) in p.fields.iter().enumerate() {
            let name = text(&mut a, f.name);
            a.0[field + i * 2..field + i * 2 + 2].copy_from_slice(&[name, f.ty.0]);
        }
        for (i, r) in p.routes.iter().enumerate() {
            let pages = if let Some(v) = p.route_static_pages(r) {
                let refs = v.iter().map(|s| a.text(s)).collect::<Vec<_>>();
                let first = a.push(&[refs.len() as u32]);
                a.push(&refs);
                first
            } else {
                0
            };
            let row = [
                text(&mut a, r.name),
                text(&mut a, r.pattern),
                r.parent.map_or(u32::MAX, |v| v.0),
                r.tab as u32,
                r.notfound as u32,
                pages,
                text(&mut a, r.pages),
                r.presentation as u32,
                text(&mut a, r.detents),
            ];
            a.0[routes + i * 9..routes + i * 9 + 9].copy_from_slice(&row);
        }
        for (i, r) in p.route_params.iter().enumerate() {
            let row = [
                r.route.0,
                text(&mut a, r.name),
                r.kind as u32,
                text(&mut a, r.enum_values),
                r.required as u32,
                r.identity as u32 | (r.is_query as u32) << 1,
                text(&mut a, r.default_value),
            ];
            a.0[param + i * 7..param + i * 7 + 7].copy_from_slice(&row);
        }
        for (i, q) in p.query_params.iter().enumerate() {
            a.0[query + i] = text(&mut a, q.name)
        }
        for (i, r) in p.redirects.iter().enumerate() {
            let row = [
                r.to_route.0,
                text(&mut a, r.from_pattern),
                text(&mut a, r.param_map),
                r.status as u32,
            ];
            a.0[rd + i * 4..rd + i * 4 + 4].copy_from_slice(&row);
        }
        for (i, w) in p.route_windows.iter().enumerate() {
            a.0[windows + i * 2..windows + i * 2 + 2].copy_from_slice(&[w.route.0, w.policy]);
        }
        for (i, s) in p.route_splits.iter().enumerate() {
            a.0[splits + i * 3..splits + i * 3 + 3].copy_from_slice(&[
                s.route.0,
                s.width,
                s.min_width,
            ]);
        }
        a
    }
}
