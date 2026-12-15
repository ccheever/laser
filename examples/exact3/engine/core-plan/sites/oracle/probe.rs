mod facts;
use crate::{panels, sites, tags, visibility};
use exact_plan::{NodesId, Plan};
const WORDS:&str="hidden visible scroll auto clip tabpanel header section textarea fixed content dialog sticky table caption thead tbody tfoot tr th td button progress file select range date time datetime-local radio switch ltr rtl list paragraph blockquote relative flex-start start normal flex row dl dd style.visibility terminal";
fn domain(closed: bool, themed: &[u32]) -> u32 {
    if closed {
        1 + themed.iter().copied().max().unwrap_or(0)
    } else {
        0
    }
}
fn word(s: &str) -> u32 {
    WORDS
        .split_ascii_whitespace()
        .position(|w| w == s)
        .map_or(0, |i| i as u32 + 1)
}
fn record(dst: &mut Vec<u32>, op: u32, id: u32, a: u32, b: u32, values: &[u32]) {
    dst.extend([op, id, a, b, values.len() as u32]);
    dst.extend(values);
}

pub fn harvest(p: &Plan) {
    use std::hash::{Hash, Hasher};
    let Some(dir) = std::env::var_os("CP_HARVEST") else {
        return;
    };
    // A cold Cargo build also invokes exact-core-plan from build scripts.
    // Only collect inputs from the test binaries.
    if std::env::current_exe()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("build-script")
    {
        return;
    }
    let mut hasher = std::hash::DefaultHasher::new();
    p.encode().hash(&mut hasher);
    let path = std::path::PathBuf::from(dir).join(format!("{:016x}", hasher.finish()));
    if path.exists() {
        return;
    }
    let mut children = vec![0; p.nodes.len()];
    for n in p.nodes.iter() {
        if let Some(id) = n.parent {
            children[id.0 as usize] += 1;
        }
    }
    let f = facts::Facts::new(p, None, &children, None, true);
    let mut q = Vec::new();
    record(&mut q, 1, 0, 0, 0, &[panels::native_bar(p)]);
    record(&mut q, 2, 0, 0, 0, &[panels::tabs(p)]);
    record(&mut q, 3, 0, 0, 0, &[panels::deferred(p) as u32]);
    let (used, lists) = sites::bound_overflows(p);
    let mut bound = vec![used.len() as u32, lists as u32];
    bound.extend(used.into_iter().map(u32::from));
    record(&mut q, 8, 0, 0, 0, &bound);
    for (lists, ports) in [
        sites::horizontal_ports::<false>(p, &children),
        sites::horizontal_ports::<true>(p, &children),
    ]
    .into_iter()
    .enumerate()
    {
        record(
            &mut q,
            9,
            0,
            lists as u32,
            0,
            &ports.into_iter().map(u32::from).collect::<Vec<_>>(),
        );
    }
    record(
        &mut q,
        10,
        0,
        0,
        0,
        &[tags::needs_conditional_descriptions(p) as u32],
    );
    for (i, n) in p.nodes.iter().enumerate() {
        let id = i as u32;
        record(
            &mut q,
            4,
            id,
            0,
            0,
            &[visibility::hidden_label(p, &n) as u32],
        );
        record(
            &mut q,
            5,
            id,
            0,
            0,
            &[visibility::at(p, NodesId(id)) as u32],
        );
        let none = u32::MAX;
        let mut scalar = |op, a, b, x| record(&mut q, op, id, a, b, &[x]);
        scalar(11, 0, 0, sites::enclosing_row(p, &n).map_or(none, |x| x.0));
        for key in [
            crate::vocab::PropId::Type,
            crate::vocab::PropId::Href,
            crate::vocab::PropId::SemanticTag,
        ] {
            scalar(
                12,
                key as u32,
                0,
                sites::literal_prop(p, &n, key).map_or(none, |x| x.0),
            );
        }
        scalar(13, 0, 0, sites::button_box(p, &n) as u32);
        scalar(14, 0, 0, sites::dialog_block(p, &n) as u32);
        scalar(15, 0, 0, sites::popover_block(p, &n) as u32);
        scalar(
            16,
            0,
            0,
            sites::table_part(p, &n).map_or(none, |k| k as u32),
        );
        scalar(
            17,
            0,
            0,
            sites::form_control(p, &n).map_or(none, |k| k as u32),
        );
        scalar(18, 0, 0, sites::button(p, &n) as u32);
        scalar(19, 0, 0, sites::progress(p, &n).map_or(none, |k| k as u32));
        scalar(20, 0, 0, sites::needs_clips(p, &n) as u32);
        let [x, y] = sites::clip_axes(p, &n);
        let axes = x as u32 + 2 * y as u32;
        scalar(21, 0, 0, axes);
        for w in [0, 10, 11] {
            if let Some(b) = n.bindings.iter().map(|j| p.binding(j)).find(|b| {
                crate::direct(p.code(b.expr), exact_plan::Opcode::Str)
                    .map_or(0, |s| word(p.str(exact_plan::StrId(s))))
                    == w
            }) {
                scalar(22, w, 0, sites::editor_sizing(p, &n, &b) as u32);
            }
        }
        scalar(23, 0, 0, sites::Site::section_header(p, NodesId(id)) as u32);
        for (w, s) in [(43, "dl"), (44, "dd")] {
            scalar(26, w, 0, tags::conditional_scope(p, &n, s) as u32);
        }
        let mut ancestors = vec![0];
        ancestors.extend(
            sites::ancestor_nodes(p, Some(NodesId(id)), None)
                .iter()
                .map(|x| x.0),
        );
        ancestors[0] = ancestors.len() as u32 - 1;
        record(&mut q, 7, id, none, 0, &ancestors);
        let site = sites::Site::with_styles(p, NodesId(id), None, Some(crate::CLIPS));
        record(
            &mut q,
            33,
            id,
            axes,
            none,
            &[
                site.declaration,
                site.node_type as u32,
                site.control.map_or(none, |x| x.0),
                site.root as u32,
                site.clips as u32,
                none,
                site.press as u32,
            ],
        );
        let mut timed = vec![0];
        sites::timed_progress(p, &n, &mut |s, c| {
            assert_eq!(c, 1);
            timed.push(match s.as_str() {
                "value.prop.start" => 274,
                "value.prop.end" => 275,
                _ => panic!(),
            })
        });
        timed[0] = timed.len() as u32 - 1;
        record(&mut q, 34, id, 0, 0, &timed);
        for regional in [false, true] {
            use exact_core::style_ir::{StyleOperand, StyleValue};
            let mut rules = vec![];
            if regional {
                tags::defaults::<true>(p, &n, &mut rules)
            } else {
                tags::defaults::<false>(p, &n, &mut rules)
            }
            let mut v = vec![rules.len() as u32];
            for rule in rules {
                let (t, x) = match rule.operand {
                    StyleOperand::Implied(StyleValue::Em(x)) => (1, x),
                    StyleOperand::Implied(StyleValue::Length(x)) => (2, x as u32),
                    _ => panic!(),
                };
                v.extend([rule.property.0 as u32, t, x, rule.order]);
            }
            record(&mut q, 35, id, 0, regional as u32, &v);
        }
        for v in n.bindings.iter() {
            let b = p.binding(v);
            record(
                &mut q,
                6,
                id,
                facts::key(&b),
                0,
                &[visibility::carried(p, &n, &b) as u32],
            );
        }
    }
    let mut bytes = Vec::new();
    for x in [f.data.len() as u32, f.code.len() as u32]
        .iter()
        .chain(&f.data)
        .chain(&q)
    {
        bytes.extend(x.to_le_bytes());
    }
    bytes.extend(f.code);
    std::fs::write(path, bytes).unwrap();
}

#[test]
fn sites_boundary_vectors() {
    use exact_plan::{asm::Asm, builder::PlanBuilder, BindingKind, BindingsRow};
    let mut seed = 0x5be11u32;
    for i in 0..96 {
        let mut builder = PlanBuilder::new(0, 0);
        let mut literal = |kind, id, s: &str| {
            let mut asm = Asm::new();
            asm.str(builder.str(s));
            BindingsRow {
                kind,
                id,
                expr: builder.code(asm),
                written: true,
            }
        };
        use BindingKind::{Prop, Style};
        let nav = literal(Prop, [51, 220, 259, 52][i % 4], "key");
        let back = literal(Prop, 52, "back");
        let tab = literal(Prop, 21, "tabpanel");
        let ty = literal(
            Prop,
            15,
            [
                "button",
                "progress",
                "radio",
                "date",
                "select",
                "file",
                "datetime-local",
                "range",
                "time",
                "custom",
            ][i % 10],
        );
        let tag = literal(
            Prop,
            33,
            [
                "table", "thead", "tbody", "tfoot", "tr", "th", "td", "caption", "dl", "dd",
                "dialog", "textarea",
            ][i % 12],
        );
        let role = literal(Prop, 21, "switch");
        let direction = literal(Style, 42, ["ltr", "rtl", "auto"][i % 3]);
        let vis = literal(Style, 120, "hidden");
        let text = literal(Prop, 0, "title");
        let sizing = literal(Style, 80, "fixed");
        let value = literal(Prop, 17, "v");
        let start = literal(Prop, 274, "start");
        let end = literal(Prop, 275, "end");
        let pop = literal(Prop, 45, "auto");
        let sticky = literal(Style, 23, "sticky");
        let overflow = literal(
            Style,
            33,
            ["clip", "hidden", "visible", "auto", "scroll"][i % 5],
        );
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let root = builder.node(0, None, None, 0, &[nav, back, direction], &[], None);
        let child = builder.node(0, Some(root), None, 0, &[tab, tag, overflow], &[], None);
        builder.node(
            8,
            Some(root),
            None,
            1,
            &[ty, role, value, start, end][..1 + (seed as usize % 5)],
            &[],
            None,
        );
        builder.node(
            1,
            Some(child),
            None,
            0,
            &[vis, text, vis][..1 + i % 3],
            &[],
            None,
        );
        builder.node(5, Some(root), None, 2, &[tag, sizing], &[], None);
        builder.node(
            0,
            Some(root),
            None,
            3,
            &[pop, sticky][..1 + i % 2],
            &[],
            None,
        );
        builder.route("test", "/test", None, i % 2 == 0, false);
        harvest(&builder.finish().unwrap());
    }
}
