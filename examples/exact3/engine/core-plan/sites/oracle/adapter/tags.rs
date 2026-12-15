use crate::sites_abi::{facts::Facts, k, plan, row, word, NONE};
use exact_core::{
    style_ir::{StyleIr, StyleOperand, StylePropId, StyleRule, StyleSite, StyleValue},
    CoreFault, SlotId, Turn,
};
use exact_plan::{BindingsId, NodesId, NodesRow, Opcode, Plan, StrId};

pub fn needs_conditional_descriptions(p: &Plan) -> bool {
    plan(p, 10) != 0
}
pub(super) fn conditional_scope(p: &Plan, n: &NodesRow, s: &str) -> bool {
    row(p, n, 26, word(s), 0) != 0
}

pub(super) fn inspect(
    p: &Plan,
    n: &NodesRow,
    descriptions: Option<&crate::regions::DescriptionMargins>,
    in_region: &mut impl FnMut(NodesRow) -> bool,
    missing: &mut impl FnMut(String, usize),
) -> bool {
    let f = Facts::new(p, Some(*n), &[], &[], None, false);
    let id = p.nodes.len() as u32;
    let mut next = 0;
    let mut reported = false;
    loop {
        let binding = f.scalar(27, id, next, 0);
        if binding == NONE {
            break;
        }
        next = binding + 1;
        let b = p.binding(BindingsId(binding));
        let fixed = crate::direct(p.code(b.expr), Opcode::Str);
        let mut feed = |s: Option<&str>| {
            let w = s.map_or(NONE, word);
            let mut replies = fixed.is_some() as u32;
            loop {
                match f.scalar(28, id, w, replies) {
                    1 => replies |= 2 + 4 * u32::from(in_region(*n)),
                    2 => {
                        replies |= 8 + 16
                            * u32::from(
                                descriptions.is_some_and(|link| (link.accepts)(p, n, s.unwrap())),
                            )
                    }
                    flags => {
                        reported = k::cp_sites_report(reported, flags).unwrap();
                        if flags & 8 != 0 {
                            missing(format!("value.prop.semanticTag.{}", s.unwrap()), 1);
                        }
                        if flags & 16 != 0 {
                            missing("value.prop.semanticTag".into(), 1);
                        }
                        break;
                    }
                }
            }
        };
        if let Some(i) = fixed {
            feed(Some(p.str(StrId(i))));
        } else if !crate::closed_words(p, &b, |s| feed(Some(s))) {
            feed(None);
        }
    }
    reported
}
pub(super) fn defaults<const REGIONAL: bool>(p: &Plan, n: &NodesRow, rules: &mut Vec<StyleRule>) {
    let dst = Facts::new(p, Some(*n), &[], &[], None, false).run(
        35,
        p.nodes.len() as u32,
        rules.len() as u32,
        REGIONAL as u32,
        9,
    );
    for v in dst[1..].chunks_exact(4).take(dst[0] as usize) {
        let value = match v[1] {
            1 => StyleValue::Em(v[2]),
            2 => StyleValue::Length(v[2] as i32),
            _ => unreachable!(),
        };
        rules.push(StyleRule {
            selector: Default::default(),
            specificity: 0,
            order: v[3],
            property: StylePropId(v[0] as u16),
            operand: StyleOperand::Implied(value),
        });
    }
}
pub(super) fn mount(
    p: &Plan,
    turn: &mut Turn<'_>,
    node: SlotId,
    value: Option<&exact_plan::Value>,
) -> Result<(), CoreFault> {
    let w = value.and_then(exact_plan::Value::as_str).map_or(0, word);
    if k::cp_sites_mount(w, NONE, 0).unwrap() == 0 {
        return Ok(());
    }
    let id = turn.declaration(node);
    let n = id.map(|i| p.node(NodesId(i)));
    match k::cp_sites_mount(w, id.unwrap_or(NONE), n.map_or(0, |n| n.node_type as u32)).unwrap() {
        0 => Ok(()),
        1 => Err(CoreFault::InvalidPlan),
        2 => {
            let mut rules = vec![StyleRule::initial_content_box()];
            defaults::<true>(p, &n.unwrap(), &mut rules);
            turn.set_layout_style(node, StyleSite::new(StyleIr::compile(&rules)?))
        }
        _ => unreachable!(),
    }
}
