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
    let mut promoted = None;
    let mut ltr = None;
    let mut f = facts::Facts::new(p, None, &children, None, true);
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
        scalar(24, 0, 0, sites::foreground_text(p, NodesId(id)) as u32);
        for j in n.bindings.iter() {
            if crate::plain_text_style(p, &n, &p.binding(j)) == Some(true) {
                let at = f.data[3] as usize + 15 * j.0 as usize;
                f.data[at + 14] = 1;
            }
        }
        // The real style link receives only the placeholder writer selected
        // by with_styles. Encode the expression span as the callback reply.
        let linked = sites::Site::with_styles(
            p,
            NodesId(id),
            Some(|_, b, _| {
                Some(crate::Declaration::PlaceholderColour([
                    b.expr.offset,
                    b.expr.len,
                ]))
            }),
            None,
        );
        let placeholder = linked.placeholder_colour.map_or(none, |pair| {
            n.bindings
                .iter()
                .filter(|j| {
                    let b = p.binding(*j);
                    b.kind == exact_plan::BindingKind::Style
                        && b.id == crate::vocab::StyleId::PlaceholderColor as u16
                        && [b.expr.offset, b.expr.len] == pair
                })
                .last()
                .unwrap()
                .0
        });
        scalar(25, 0, 0, placeholder);
        let lower = |entry| match entry {
            Some(crate::support::Lower::Node(kind)) => kind as u32,
            Some(_) => 254,
            None => 255,
        };
        let key = crate::ordinal("node", crate::catalog::NODES, n.node_type.into());
        let flags = lower(crate::support::lookup(&key)) | (lower(crate::lists::lookup(&key)) << 8);
        scalar(
            29,
            flags,
            0,
            sites::selected_layout_kind::<false, 0>(p, &n).map_or(none, |kind| kind as u32),
        );
        const ROWS: u32 = crate::IMAGES | crate::CONTROLS;
        scalar(
            29,
            flags | 65536,
            ROWS,
            sites::selected_layout_kind::<true, ROWS>(p, &n).map_or(none, |kind| kind as u32),
        );
        for port in [false, true] {
            let units = sites::observed_height(p, &n, port).map_or(0, |h| (h * 64.) as u32);
            scalar(30, port as u32, 0, units);
        }
        scalar(
            31,
            0,
            0,
            sites::observed_right(p, NodesId(id), &mut ltr) as u32,
        );
        scalar(
            32,
            0,
            0,
            sites::native_paragraph(p, NodesId(id), &mut promoted) as u32,
        );
        let at = f.data[1] as usize + 10 * i;
        f.data[at + 9] = promoted.as_ref().unwrap().contains(&id) as u32;
        // Observe the original private tag iterator one binding at a time.
        // A regional callback with no accepting link gives a complete
        // decision independent of sibling direction and margin writers.
        let mut start = 0;
        for j in n.bindings.iter() {
            let mut one = n;
            one.bindings.start = j.0;
            one.bindings.len = 1;
            let Some(b) = tags::observed_tag(p, &one) else {
                continue;
            };
            let fixed = crate::direct(p.code(b.expr), exact_plan::Opcode::Str);
            record(&mut q, 27, id, start, 0, &[j.0]);
            record(&mut q, 36, id, start, 0, &[j.0, fixed.unwrap_or(none)]);
            start = j.0 + 1;
            let mut reports = Vec::new();
            let regional = tags::inspect(p, &one, None, &mut |_| true, &mut |s, count| {
                assert_eq!(count, 1);
                reports.push(s);
            });
            let mut emit = |s: &str| {
                let diagnostic = format!("value.prop.semanticTag.{s}");
                let refused = reports.iter().any(|r| r == &diagnostic);
                // Only description words ask for the region callback.
                let desc = regional && matches!(s, "dl" | "dd");
                let reply = 4 * u32::from(desc) + 8 * u32::from(refused);
                record(
                    &mut q,
                    28,
                    id,
                    word(s),
                    14 + u32::from(fixed.is_some()),
                    &[reply],
                );
            };
            if let Some(x) = fixed {
                emit(p.str(exact_plan::StrId(x)));
            } else if !crate::closed_words(p, &b, &mut emit) {
                assert!(reports.iter().any(|s| s == "value.prop.semanticTag"));
                record(&mut q, 28, id, none, 0, &[16]);
            }
        }
        record(&mut q, 27, id, start, 0, &[none]);
        record(&mut q, 36, id, start, 0, &[none, none]);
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
    use exact_plan::{TypeKind, Value};
    // A real slot test drives the nonliteral td branch in inspect.
    let mut b = PlanBuilder::new(0, 0);
    let boolean = b.primitive(TypeKind::Bool);
    let initial = b.constant(&Value::Bool(true));
    let slot = b.slot("choice", boolean, initial);
    let mut code = Asm::new();
    let no = code.label();
    let end = code.label();
    code.load_slot(slot)
        .jump_if_false(no)
        .str(b.str("td"))
        .jump(end)
        .place(no)
        .str(b.str("button"))
        .place(end);
    let tag = BindingsRow {
        kind: BindingKind::Prop,
        id: 33,
        expr: b.code(code),
        written: true,
    };
    let root = b.node(0, None, None, 0, &[tag], &[], None);
    let text = b.node(1, Some(root), None, 0, &[], &[], None);
    b.node(1, Some(text), None, 0, &[], &[], None);
    let wrap = BindingsRow {
        kind: BindingKind::Style,
        id: 87,
        expr: initial,
        written: true,
    };
    b.node(1, Some(root), None, 1, &[wrap], &[], None);
    let placeholder = BindingsRow {
        kind: BindingKind::Style,
        id: 205,
        expr: b.constant(&Value::str("red")),
        written: true,
    };
    b.node(5, Some(root), None, 2, &[placeholder], &[], None);
    b.route("test", "/test", None, true, false);
    harvest(&b.finish().unwrap());
    for height in [0.5, 1.0, 1.5, 2.0] {
        let mut b = PlanBuilder::new(0, 0);
        let mut code = Asm::new();
        code.number(height);
        let size = BindingsRow {
            kind: BindingKind::Style,
            id: 1,
            expr: b.code(code),
            written: true,
        };
        b.node(0, None, None, 0, &[size], &[], None);
        b.route("test", "/test", None, true, false);
        harvest(&b.finish().unwrap());
    }
}
