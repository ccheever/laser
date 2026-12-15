use super::inline::{control_digest, harness};
use crate::{
    captures::data_path,
    document::Node,
    engine::{read_for, Reading},
    geometry::{compare_all, unpublished_in, Comparison, Frames},
    lc_inline_abi as k,
};
use exact_layout_block::BlockRule;
pub fn omit(
    family: &str,
    cases: &[(String, Node)],
    rule: BlockRule,
    also: impl Fn(&str, &mut Frames),
) -> Vec<(String, Comparison, usize)> {
    let data = std::fs::read_to_string(data_path(&format!("controls-{family}.tsv"))).unwrap();
    assert_eq!(
        k::lc_inline_rows(data.as_bytes()).unwrap() as usize,
        cases.len()
    );
    let mut pos = [0; 3];
    let mut out = Vec::new();
    for (name, node) in cases {
        let want =
            super::lc_comparison::expected(&data, &mut pos, name, &control_digest(family, node));
        let seeds = crate::engine::Seeds {
            omitted: Some(rule),
            ..Default::default()
        };
        let mut actual = match crate::engine::read_seeded_for(harness(), node, seeds) {
            Ok(Reading::Frames(actual)) => actual,
            other => panic!("{name} is not read as frames with {rule:?} left out: {other:?}"),
        };
        also(name, &mut actual);
        let missing = |frames: &Frames| {
            unpublished_in(&want, frames)
                .into_iter()
                .map(|v| u32::try_from(v).unwrap())
                .collect::<Vec<_>>()
        };
        let omitted = missing(&actual);
        let applied = if omitted.is_empty() {
            None
        } else {
            match read_for(harness(), node) {
                Ok(Reading::Frames(a)) => Some(missing(&a)),
                _ => None,
            }
        };
        let lost = k::lc_controls_seeds_lost(
            &omitted,
            applied.as_deref().unwrap_or_default(),
            applied.is_some(),
        )
        .unwrap();
        let result = compare_all(&want, &actual);
        if k::lc_controls_seeds_omitting(
            result.unpublished.try_into().unwrap(),
            lost,
            result.difference.is_some(),
        )
        .unwrap()
        {
            out.push((name.clone(), result, lost as usize));
        }
    }
    out
}

pub fn rows(
    family: &str,
    cases: &[(String, Node)],
    rule: BlockRule,
    also: impl Fn(&str, &mut Frames),
) -> Result<String, String> {
    let mut differing = String::new();
    for (name, _) in super::inline::compare(family, cases, |_| {}) {
        assert!(!name.contains(['\r', '\n']));
        differing.push_str(&name);
        differing.push('\n');
    }
    let mut rows = Vec::new();
    for (name, result, lost) in omit(family, cases, rule, also) {
        let edge = result.difference.map(|d| d.to_string()).unwrap_or_default();
        let mut buf = vec![0; family.len() + name.len() + edge.len() + 3];
        let n = k::lc_controls_seeds_turned_rows(
            family.as_bytes(),
            name.as_bytes(),
            edge.as_bytes(),
            differing.as_bytes(),
            lost.try_into().unwrap(),
            result.unpublished.try_into().unwrap(),
            &mut buf,
        )
        .unwrap();
        match n {
            -2 => return Err(format!("{name} is left unpublished with {rule:?} left out")),
            -3 => panic!("{name} has unpublished boxes"),
            -4 => panic!("missing edge for {name}"),
            n if n >= 0 => rows.extend_from_slice(&buf[..n as usize]),
            _ => unreachable!(),
        }
    }
    if !k::lc_controls_seeds_turns_exactly(&rows).unwrap() {
        return Err(format!("{rule:?} turns no control of {family}"));
    }
    Ok(String::from_utf8(rows).unwrap())
}

pub fn turns(turned: &[(String, Comparison)], name: &str, node: usize, edge: &str) {
    for (case, result) in turned {
        let (id, field) = result
            .difference
            .map(|d| (d.node, d.edge))
            .unwrap_or((0, ""));
        match k::lc_controls_seeds_turns(
            case.as_bytes(),
            name.as_bytes(),
            field.as_bytes(),
            edge.as_bytes(),
            id.try_into().unwrap(),
            node.try_into().unwrap(),
        )
        .unwrap()
        {
            0 => continue,
            1 => {
                assert!(result.difference.is_some());
                return;
            }
            _ => panic!("{name} turned at the wrong edge"),
        }
    }
    panic!("{name} did not turn")
}
