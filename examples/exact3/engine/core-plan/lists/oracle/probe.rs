use super::facts::*;
use super::*;
use crate::{AdmissionHost, Links, StyleColumn};
use exact_core::style_ir::{StyleOperand, StyleValue};
use std::collections::BTreeSet;
use std::hash::{Hash, Hasher};
fn code(s: &str) -> u32 {
    1 + repairs().position(|(key, _)| key == s).unwrap() as u32
}
fn push(dst: &mut Vec<u32>, op: u32, id: u32, data: &[u32]) {
    dst.extend([op, id, data.len() as u32]);
    dst.extend(data);
}
pub(crate) fn harvest<const SELECT: u32>(p: &Plan, links: Links, host: AdmissionHost) {
    let Some(dir) = std::env::var_os("CP_LIST_VECTORS") else {
        return;
    };
    if !p.nodes.iter().any(|n| n.node_type == NodeType::List as u8) {
        return;
    }
    let column = links.style_column.unwrap_or(StyleColumn::Web);
    let f = Facts::new::<SELECT>(p, Some((links, host)), Some(column), true);
    let mut results = vec![];
    push(&mut results, 1, 0, &[uses_window(p) as u32]);
    for (i, n) in p.nodes.iter().enumerate() {
        let id = NodesId(i as u32);
        let mut found = vec![0];
        inspect::<SELECT>(p, id, links, host, &mut |s, site| {
            let (tag, v) = match site {
                AdmissionSite::Binding(b) => (1, b.0),
                AdmissionSite::Node(x) => (0, x.0),
                _ => unreachable!(),
            };
            found.extend([code(&s), tag, v]);
            found[0] += 1;
        });
        push(&mut results, 9, id.0, &found);
        if n.node_type == NodeType::List as u8 {
            push(&mut results, 2, id.0, &[enabled(p, id) as u32]);
            push(&mut results, 3, id.0, &[fallback_eager(p, id) as u32]);
            push(&mut results, 4, id.0, &[cells::pads_rows(p, id) as u32]);
            let opts = match Options::read(p, id) {
                Err(e) => vec![code(e)],
                Ok(o) => {
                    let [a, b, x, y] = o.margin.words();
                    let h = o.estimate.to_bits();
                    vec![
                        0,
                        h as u32,
                        (h >> 32) as u32,
                        o.initial as u32,
                        o.follow_end as u32,
                        a as u32,
                        (a >> 32) as u32,
                        b as u32,
                        (b >> 32) as u32,
                        x as u32,
                        y as u32,
                    ]
                }
            };
            push(&mut results, 5, id.0, &opts);
        }
        let mut rules = vec![];
        cells::rules(p, id, column, &mut rules);
        let mut implied = vec![rules.len() as u32];
        for rule in rules {
            let (tag, val) = match rule.operand {
                StyleOperand::Implied(StyleValue::Factor(u)) => (1, u),
                StyleOperand::Implied(StyleValue::Length(n)) => (2, n as u32),
                StyleOperand::Implied(StyleValue::Keyword(k)) => (3, u32::from(k)),
                _ => unreachable!(),
            };
            implied.extend([rule.property.0 as u32, tag, val, rule.order]);
        }
        push(&mut results, 6, id.0, &implied);
    }
    if let Some(regions) = links.regions {
        let words = cells::program_words(p, column, regions);
        push(&mut results, 10, regions.kept.is_some() as u32, &words);
    }
    for contextual in [false, true] {
        let mut regions = vec![0];
        for (r, id) in window_regions(p, contextual) {
            regions.extend([r, id.0]);
            regions[0] += 1;
        }
        push(&mut results, 7, contextual as u32, &regions);
        let mut filled = BTreeSet::new();
        let arms = window_arms(p, contextual, &mut filled);
        let mut v = vec![arms.len() as u32];
        v.extend(arms.iter().map(|a| a.map_or(NONE, |x| x.0)));
        v.push(filled.len() as u32);
        v.extend(filled.into_iter().map(|x| x.0));
        push(&mut results, 8, contextual as u32, &v);
    }
    let mut bytes = Vec::new();
    for x in [f.d.len() as u32, f.text.len() as u32]
        .into_iter()
        .chain(f.d)
        .chain(results)
    {
        bytes.extend(x.to_le_bytes());
    }
    bytes.extend(f.text);
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hash);
    std::fs::write(
        std::path::Path::new(&dir).join(format!("{:016x}", hash.finish())),
        bytes,
    )
    .unwrap();
}

#[cfg(test)]
#[path = "boundaries.rs"]
mod boundaries;
