// One selected entry per process. Each comparison requires its own ABI
// operation, even when the reference answer is the default result.
static SKIP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
static INJECTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn bypass(name: &str) -> bool {
    let skip = SKIP.get().is_some_and(|target| target == name);
    if skip {
        INJECTED.store(true, Relaxed);
    }
    skip
}

fn entry(name: &str) -> bool {
    use crate::vocab::StyleId;
    use exact_plan::{ArmsId, RegionKind};

    macro_rules! check {
        ($entry:ident, $op:literal, $reference:expr, $adapter:expr) => {
            if name == stringify!($entry) {
                let want = $reference;
                CALLS[$op].store(0, Relaxed);
                let got = $adapter;
                if !seen($op) || got != want {
                    eprintln!(
                        "{name}: op {} called {}, expected {want:?} got {got:?}",
                        $op,
                        seen($op)
                    );
                    return false;
                }
                return true;
            }
        };
    }
    macro_rules! style_check {
        ($entry:ident, $op:literal, $($arg:expr),*) => {
            check!($entry, $op, style::$entry($($arg),*), k_style::$entry($($arg),*));
        };
    }

    let p = arm_plan(RegionKind::Each);
    let id = ArmsId(0);
    let arm = Some(id);
    check!(
        guard_in_scope,
        12,
        display_scope::guard_in_scope(&p, arm, id),
        k_scope::guard_in_scope(&p, arm, id)
    );
    check!(
        grid_guard,
        12,
        style::grid_guard_in_scope::<false>(&p, arm, id),
        k_scope::grid_guard(&p, arm, id, false)
    );
    check!(
        grid_guard_in_scope,
        12,
        style::grid_guard_in_scope::<true>(&p, arm, id),
        k_style::grid_guard_in_scope::<true>(&p, arm, id)
    );
    if name == "guard_payload" {
        let fills = std::collections::BTreeMap::new();
        let mut ok = true;
        for depth in [0, 1, usize::MAX] {
            for op in [Opcode::LoadItem, Opcode::LoadBound] {
                for table in [None, Some(&fills)] {
                    let code = if table.is_some() { 14 } else { 13 };
                    CALLS[code].store(0, Relaxed);
                    let want = display_scope::guard_payload::<true>(&p, table, arm, depth, op);
                    let got = k_scope::guard_payload::<true>(&p, table, arm, depth, op);
                    ok &= seen(code) && want == got;
                }
            }
        }
        return ok;
    }
    if name == "display_in_scope" {
        return scope::<true>() & scope::<false>();
    }
    if name == "centered_caption" {
        return caption();
    }
    if name == "unread_rows" {
        return unread();
    }
    if name == "tier2_text_promotions" {
        return shared();
    }

    let mut p = Plan::default();
    for (id, word) in [
        (174, "text"),
        (203, "none"),
        (37, "1fr"),
        (24, "10%"),
        (204, "balance"),
        (35, "1"),
    ] {
        binding(&mut p, id, word);
    }
    node(&mut p, 0, None, 0, 6);
    node(&mut p, 1, Some(0), 0, 1);
    let id = NodesId(0);
    let n = p.node(id);
    let b = p.binding(BindingsId(0));
    let outline = p.binding(BindingsId(1));
    let grid = p.binding(BindingsId(2));
    let top = p.binding(BindingsId(3));
    let typo = p.binding(BindingsId(4));
    let stack = p.binding(BindingsId(5));
    let counts = crate::Counts::from([
        ("layout.computed-offset-basis".into(), 1),
        ("style.opacity".into(), 1),
    ]);
    check!(
        tier2_carried_style,
        0,
        tier2::tier2_carried_style(204),
        k_tier::tier2_carried_style(204)
    );
    check!(
        needs_tier2_text,
        2,
        tier2::needs_tier2_text(&p),
        k_tier::needs_tier2_text(&p)
    );
    check!(
        format_tier2_promotion_diagnostic,
        3,
        tier2::format_tier2_promotion_diagnostic(&[]),
        k_tier::format_tier2_promotion_diagnostic(&[])
    );
    style_check!(style_operand, 30, StyleId::LetterSpacing);
    style_check!(unread_style, 31, StyleId::LetterSpacing);
    style_check!(measures_typography, 33, &p);
    style_check!(typography_style, 33, &typo);
    style_check!(stacking_style, 34, &stack);
    style_check!(needs_paint_order, 35, &counts);
    style_check!(needs_offset_bases, 36, &counts);
    check!(
        paint_order_key,
        37,
        style::paint_order_key::<0>(links()),
        k_style::paint_order_key::<0>(links())
    );
    style_check!(ordinal, 39, "style", crate::catalog::STYLES, u16::MAX);
    style_check!(binding_name, 59, &b);
    style_check!(selection_binding, 20, &p, &b);
    style_check!(outline_none, 21, &p, &outline);
    style_check!(plain_text_style, 22, &p, &n, &b);
    style_check!(selection_boundary, 23, &p, &n);
    style_check!(uses_text_selection, 24, &p);
    check!(
        selectable_text,
        25,
        style::selectable_text::<67108864>(&p, NodesId(1)),
        k_style::selectable_text::<67108864>(&p, NodesId(1))
    );
    style_check!(selectable_group, 26, &p, id, &b);
    check!(
        suppress_focus_ring,
        27,
        style::suppress_focus_ring::<134217728>(&p, &n),
        k_style::suppress_focus_ring::<134217728>(&p, &n)
    );
    style_check!(uses_selection_group, 28, &p);
    style_check!(grid_style_links, 41, &p);
    check!(
        grid_templates,
        42,
        style::grid_templates::<false>(&p, &grid).collect::<Vec<_>>(),
        k_style::grid_templates::<false>(&p, &grid).collect::<Vec<_>>()
    );
    check!(
        grid_template_id,
        43,
        style::grid_template_id::<true>(&p, &grid, "1fr"),
        k_style::grid_template_id::<true>(&p, &grid, "1fr")
    );
    check!(
        grid_column_count,
        44,
        style::grid_column_count::<false>(&p, &grid, |_| Some(1)),
        k_style::grid_column_count::<false>(&p, &grid, |_| Some(1))
    );
    let styles = crate::StyleUnit {
        grid: Some(crate::GridLink {
            guard_in_scope: None,
            configure: |_, driver| Ok(driver),
            columns: |_, _| Some(usize::MAX),
        }),
        ..crate::SCALAR_STYLES
    };
    let mut boxes = [BoxStyle::default(), BoxStyle::default()];
    boxes[0].apply(
        Prop::DISPLAY,
        Val::Display(exact_core::style_ir::Display::Grid),
    );
    let (mut r, mut k) = (vec![], vec![]);
    check!(
        solver_gaps,
        45,
        {
            style::solver_gaps(
                &p,
                Some(&styles),
                &boxes,
                |i| i.checked_sub(1),
                |key| r.push(key),
            );
            r
        },
        {
            k_style::solver_gaps(
                &p,
                Some(&styles),
                &boxes,
                |i| i.checked_sub(1),
                |key| k.push(key),
            );
            k
        }
    );
    let (mut r, mut k) = (vec![], vec![]);
    check!(
        unsupported_blocks,
        46,
        {
            style::unsupported_blocks::<false>(&p, &|_| None, None, &mut |i| r.push(i));
            r
        },
        {
            k_style::unsupported_blocks::<false>(&p, &|_| None, None, &mut |i| k.push(i));
            k
        }
    );
    check!(
        percent_block_offset,
        50,
        style::percent_block_offset::<0>(&p, &top, Some(&styles)),
        k_style::percent_block_offset::<0>(&p, &top, Some(&styles))
    );
    let child = p.node(NodesId(1));
    check!(
        covers,
        51,
        (style::OFFSET_BASES.covers)(&mut Default::default(), &p, &child, styles.parse, false),
        (k_style::OFFSET_BASES.covers)(&mut Default::default(), &p, &child, styles.parse, false)
    );
    let (mut r, mut k) = (crate::Admission::default(), crate::Admission::default());
    check!(
        record,
        55,
        {
            (style::OFFSET_BASES.record)(Default::default(), &mut r);
            (r.used, r.missing)
        },
        {
            (k_style::OFFSET_BASES.record)(Default::default(), &mut k);
            (k.used, k.missing)
        }
    );
    let (mut r, mut k) = (vec![], vec![]);
    check!(
        positioned_gaps,
        56,
        {
            let count = style::positioned_gaps::<0>(
                &p,
                links(),
                &boxes,
                &[1, 0],
                |i| i.checked_sub(1),
                |key| r.push(key),
            );
            (count, r)
        },
        {
            let count = k_style::positioned_gaps::<0>(
                &p,
                links(),
                &boxes,
                &[1, 0],
                |i| i.checked_sub(1),
                |key| k.push(key),
            );
            (count, k)
        }
    );
    panic!("missing adapter comparison for {name}")
}
