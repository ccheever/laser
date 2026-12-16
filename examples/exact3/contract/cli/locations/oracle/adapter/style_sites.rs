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
        let mut origins = vec![];
        let mut requests = vec![];
        fn lend(
            origin: &Origin,
            spans: &mut Vec<Span>,
            origins: &mut Vec<u32>,
            requests: &mut Vec<usize>,
        ) -> u32 {
            let nil = u32::MAX;
            let row = match origin {
                Origin::Own(w) | Origin::Class(_, w) => {
                    let tag = matches!(origin, Origin::Class(..)) as u32;
                    if let Some(w) = w {
                        let at = spans.len() as u32;
                        requests.push(spans.len() + 1);
                        spans.extend([w.span, w.span]);
                        [tag, at, at + 1]
                    } else {
                        [tag, nil, nil]
                    }
                }
                Origin::Tag => [2, nil, nil],
                Origin::State { .. } => [3, nil, nil],
                Origin::Folded { base, .. } => [
                    4,
                    base.as_deref()
                        .map_or(nil, |o| lend(o, spans, origins, requests)),
                    nil,
                ],
            };
            let id = origins.len() / 3;
            origins.extend(row);
            id as u32
        }
        for (node, site) in self.sites.nodes.iter().enumerate() {
            let at = spans.len() as u32;
            requests.push(spans.len() + 2);
            spans.extend([site.span, site.end, site.span]);
            for (row, origin) in &site.rows {
                let id = lend(origin, &mut spans, &mut origins, &mut requests);
                raw.extend([node as u32, *row as u32, id, at, at + 1, at + 2]);
            }
        }
        let ends = self.loc_extents(requests.iter().map(|&i| spans[i]).collect());
        for (slot, end) in requests.into_iter().zip(ends) {
            spans[slot] = end
        }
        let mut dst = vec![0; raw.len() / 6 * 8];
        let mut scratch = vec![0; dst.len()];
        let n = cli_k::cli_loc_style_origins(&raw, &origins, &mut scratch, &mut dst).unwrap();
        let mut rows = dst[..usize::try_from(n).unwrap() * 4]
            .chunks_exact(4)
            .map(|r| (r[0] as u8, r[1], spans[r[2] as usize], spans[r[3] as usize]))
            .collect::<Vec<_>>();
        let plan = exact_plan::Plan::decode(bytes).map_err(|e| e.to_string())?;
        for (source, home, text) in self.loc_designs(false) {
            let design = super::LocDesign::parse(home, text, false)?;
            if design.fields.is_empty() {
                continue;
            }
            let mut data = design.data;
            let mut defs = vec![];
            let mut positions = vec![];
            for row in design.fields.chunks_exact(8) {
                defs.extend_from_slice(&row[..4]);
                positions.extend_from_slice(&row[4..6]);
            }
            let mut names = vec![];
            for token in &plan.theme {
                let s = plan.str(token.name);
                names.extend([data.len() as u32, s.len() as u32]);
                data.extend_from_slice(s.as_bytes());
            }
            let mut ids = vec![0; positions.len() / 2];
            let mut out = vec![0; crate::map::loc_capacity(4 + names.len() * 2)];
            loop {
                let n = cli_k::cli_loc_style_links(
                    text.as_bytes(),
                    &data,
                    &defs,
                    &positions,
                    &names,
                    &mut ids,
                    &mut out,
                )
                .unwrap();
                if n == -1 {
                    out.resize(crate::map::loc_grow(out.len()), 0);
                    continue;
                }
                if n < 0 {
                    return Err(super::loc_error(n));
                }
                rows.extend(out[..n as usize * 4].chunks_exact(4).map(|r| {
                    let span = Span::at(r[1] as u32, r[2] as u32, r[3] as u32, source as u32);
                    (6, r[0], span, span)
                }));
                break;
            }
        }
        Ok(rows)
    }
}
