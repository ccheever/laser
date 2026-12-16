use crate::fp::Packet;

struct Reach<'a> {
    b: Packet,
    names: Vec<&'a str>,
}

impl<'a> Reach<'a> {
    fn new(
        folding: Option<&'a exact_forma::Folding>,
        design: &exact_forma::Design,
        app: &AppParams,
        lines: &std::collections::HashMap<&str, &exact_forma::Token>,
    ) -> Self {
        let mut b = Packet::new(3);
        let mut names = Vec::new();
        let mut rows = Vec::new();
        if let Some(f) = folding {
            for (name, edges) in f
                .tokens
                .iter()
                .map(|t| (t.name.as_str(), t.names.as_slice()))
                .chain(f.icons.iter().map(|i| (i.name.as_str(), &[][..])))
            {
                names.push(name);
                let id = b.string(name);
                let list = b.strings(edges);
                rows.push(b.tuple(&[id, list]));
            }
        }
        let rows = b.list(&rows);
        b.put(0, rows);
        let icons: Vec<_> = design
            .icons
            .iter()
            .map(|t| {
                let name = b.string(&t.name.value);
                let value = b.string(&t.value.value);
                b.tuple(&[name, value])
            })
            .collect();
        let icons = b.list(&icons);
        b.put(1, icons);
        let params: Vec<_> = app
            .tokens
            .iter()
            .map(|q| {
                let name = b.string(&q.token);
                let value = b.string(
                    lines
                        .get(q.token.as_str())
                        .map_or(&q.param.default, |t| &t.value.value),
                );
                b.tuple(&[name, value])
            })
            .collect();
        let params = b.list(&params);
        b.put(2, params);
        Self { b, names }
    }
    fn pinned(
        &mut self,
        app: &AppParams,
        q: &ParamToken,
        set: Option<&exact_forma::Token>,
    ) -> Vec<String> {
        let start = self.b.0.len();
        let default = self.b.string(&q.param.default);
        let branches: Vec<_> = set
            .into_iter()
            .flat_map(|t| {
                std::iter::once(&t.value.value).chain(t.whens.iter().map(|w| &w.value.value))
            })
            .map(|v| self.b.string(v))
            .collect();
        let values = self.b.list(&branches);
        let mut ids = vec![0; self.names.len()];
        let n = cli_k::cli_fp_pinned(&self.b.0, default, values, &mut ids).unwrap();
        self.b.0.truncate(start);
        ids[..usize::try_from(n).unwrap()]
            .iter()
            .map(|&i| app.shown(self.names[i as usize]))
            .collect()
    }
}

fn group_members<'a>(app: &'a AppParams) -> Vec<Vec<(&'a ParamToken, u32)>> {
    let mut b = Packet::new(3);
    let ids = b.strings(&app.identities);
    let rows: Vec<_> = app.tokens.iter().map(|t| b.param(t)).collect();
    let ps = b.list(&rows);
    b.put(1, ps);
    b.put(2, ids);
    let mut groups = vec![0; rows.len()];
    let mut shorts = vec![0; rows.len()];
    let count = cli_k::cli_components(&b.0, &mut groups, &mut shorts).unwrap();
    let mut out = vec![Vec::new(); usize::try_from(count).unwrap()];
    for ((q, g), s) in app.tokens.iter().zip(groups).zip(shorts) {
        out[g as usize].push((q, s));
    }
    out
}
