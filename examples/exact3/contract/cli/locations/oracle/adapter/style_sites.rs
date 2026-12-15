use super::{Origin, SourceMap};
use contract_syntax::Span;
use exact_kernel_style::StyleId;

impl SourceMap {
    /// Style IDs including omitted reads.
    pub fn style_rows(&self, node: usize) -> impl Iterator<Item = StyleId> + '_ {
        self.sites.nodes.get(node).into_iter().flat_map(|s| {
            let rows = s.rows.iter().map(|x| x.0 as u32).collect::<Vec<_>>();
            let omitted = s.omitted.iter().map(|x| x.0 as u32).collect::<Vec<_>>();
            let mut dst = vec![0; rows.len() + omitted.len()];
            let n = cli_k::cli_source_map_style_rows(&rows, &omitted, &mut dst).unwrap();
            dst.truncate(n.try_into().unwrap());
            dst.into_iter().map(|id| StyleId::from_bit(id).unwrap())
        })
    }

    pub(super) fn style_sites(&self, bytes: &[u8]) -> Result<Vec<(u8, u64, Span, Span)>, String> {
        let mut raw = Vec::new();
        let mut spans = vec![];
        for (node, site) in self.sites.nodes.iter().enumerate() {
            for (row, origin) in &site.rows {
                let tag = match origin {
                    Origin::Own(_) => 0,
                    Origin::Class(..) => 1,
                    Origin::Tag => 2,
                    Origin::State { .. } => 3,
                    Origin::Folded { .. } => 4,
                };
                let mut push = |s| {
                    let id = spans.len() as u32;
                    spans.push(s);
                    id
                };
                let extent = |s| self.sites.extents.get(&s).copied().unwrap_or(s);
                let w = origin.written();
                raw.extend([
                    node as u32,
                    *row as u32,
                    tag,
                    w.map_or(u32::MAX, |w| push(w.span)),
                    w.map_or(u32::MAX, |w| push(extent(w.span))),
                    push(site.span),
                    push(site.end),
                    push(extent(site.span)),
                ]);
            }
        }
        let mut dst = vec![0; raw.len()];
        let n = cli_k::cli_style_sites(&raw, &mut dst).unwrap();
        let mut rows = dst[..usize::try_from(n).unwrap() * 4]
            .chunks_exact(4)
            .map(|r| (r[0] as u8, r[1], spans[r[2] as usize], spans[r[3] as usize]))
            .collect::<Vec<_>>();
        let plan = exact_plan::Plan::decode(bytes).map_err(|e| e.to_string())?;
        for (source, text) in self.sources.texts.iter().enumerate() {
            if !self
                .sources
                .home(source)
                .is_some_and(|h| h.ends_with(".forma"))
            {
                continue;
            }
            let design = exact_forma::parse(text).map_err(|e| format!("{e:?}"))?;
            let mut data = vec![];
            let mut defs = vec![];
            let mut positions = vec![];
            for (key, val) in design
                .tokens
                .iter()
                .chain(&design.params)
                .map(|t| (&t.name, &t.value))
                .chain(design.dials.iter().map(|d| (&d.name, &d.value)))
            {
                for s in [&key.value, &val.value] {
                    defs.extend([data.len() as u32, s.len() as u32]);
                    data.extend(s.as_bytes());
                }
                positions.push((key.line, key.col));
            }
            let mut links = vec![0; positions.len()];
            for (index, t) in plan.theme.iter().enumerate() {
                let n =
                    cli_k::cli_token_links(&data, &defs, plan.str(t.name).as_bytes(), &mut links)
                        .unwrap();
                for (link, &id) in links[..usize::try_from(n).unwrap()].iter().enumerate() {
                    let (line, col) = positions[id as usize];
                    let n = cli_k::cli_loc_declaration_end(text.as_bytes(), line.max(1)).unwrap();
                    if n < 0 {
                        return Err("a token's source line is absent".into());
                    }
                    let end = n as u32;
                    let span = Span::at(line, col, end, source as u32);
                    rows.push((6, ((index as u64) << 32) | link as u64, span, span));
                }
            }
        }
        Ok(rows)
    }
}
