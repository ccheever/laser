// Installed only in the scratch unit-test crate. Compare identical calls
// on the original bodies and on the adapter. Only successful FFI returns
// can satisfy an entry's expected function and query opcode.
use crate::{panels, sites, tags, visibility};
use exact_plan::{asm::Asm, builder::PlanBuilder, BindingKind, BindingsRow};
use std::cell::{Cell, RefCell};
use std::fmt::Write;

thread_local! {
    pub static ACTIVE: Cell<bool> = const { Cell::new(false) };
    pub static SKIP: Cell<bool> = const { Cell::new(false) };
    pub static HITS: RefCell<Vec<(&'static str, u32)>> = const { RefCell::new(Vec::new()) };
}

fn fields(s: sites::Site) -> String {
    let result = format!(
        "{:?}",
        (
            s.declaration,
            s.node_type,
            s.control,
            s.root,
            s.clips,
            s.placeholder_colour,
            s.press
        )
    );
    #[cfg(exact_native)]
    let result = format!("{result} {:?}", s.content_sizing);
    result
}

#[test]
fn entries() {
    let mut builder = PlanBuilder::new(0, 0);
    let mut bind = |kind, id, text: &str| {
        let mut asm = Asm::new();
        asm.str(builder.str(text));
        BindingsRow {
            kind,
            id,
            expr: builder.code(asm),
            written: true,
        }
    };
    let tag = bind(BindingKind::Prop, 33, "dl");
    let ty = bind(BindingKind::Prop, 15, "button");
    let vis = bind(BindingKind::Style, 120, "hidden");
    let root = builder.node(0, None, None, 0, &[tag], &[], None);
    let child = builder.node(8, Some(root), None, 0, &[ty], &[], None);
    let label = builder.node(1, Some(root), None, 1, &[vis], &[], None);
    builder.route("test", "/test", None, true, false);
    let p = &builder.finish().unwrap();
    let n = &p.node(child);
    let r = &p.node(root);
    let l = &p.node(label);
    let site = sites::Site::with_styles(p, child, None, None);
    let mut used = crate::Counts::default();
    used.insert("style.visibility".into(), 1);
    let mut results = String::new();
    let mut missing = Vec::new();
    ACTIVE.set(true);
    SKIP.set(std::env::var_os("CP_FORCE_SKIP").is_some());
    macro_rules! observe {
        ($entry:ident, $func:ident, $op:expr, $body:expr) => {{
            HITS.with_borrow_mut(Vec::clear);
            let value = $body;
            let name = stringify!($entry);
            writeln!(results, "{name}\t{value:?}").unwrap();
            if ADAPTER && !HITS.with_borrow(|hits| hits.contains(&(stringify!($func), $op))) {
                missing.push(name);
            }
        }};
        ($entry:ident, $op:literal, $body:expr) => {
            observe!($entry, cp_sites_query, $op, $body)
        };
    }
    observe!(native_bar, 1, panels::native_bar(p));
    observe!(tabs, 2, panels::tabs(p));
    observe!(deferred, 3, panels::deferred(p));
    observe!(
        selected,
        cp_visibility_selected,
        0,
        visibility::selected(&used)
    );
    observe!(
        declaration,
        cp_visibility_declaration,
        0,
        visibility::declaration(&vis)
    );
    observe!(at, 5, visibility::at(p, label));
    observe!(hidden_label, 4, visibility::hidden_label(p, l));
    observe!(carried, 6, visibility::carried(p, l, &vis));
    observe!(
        clock_minutes,
        cp_clock_minutes,
        0,
        sites::clock_minutes("23:59")
    );
    observe!(enclosing, 11, sites::enclosing(p, child));
    observe!(enclosing_row, 11, sites::enclosing_row(p, n));
    observe!(
        ancestor_nodes,
        7,
        sites::ancestor_nodes(p, Some(child), None)
    );
    observe!(
        native_paragraph,
        32,
        sites::native_paragraph(p, label, &mut None)
    );
    observe!(foreground_text, 24, sites::foreground_text(p, label));
    observe!(default, cp_sites_default, 0, fields(sites::Site::default()));
    observe!(section_header, 23, sites::Site::section_header(p, child));
    observe!(
        with_styles,
        33,
        fields(sites::Site::with_styles(p, child, None, Some(crate::CLIPS)))
    );
    observe!(control, cp_sites_control_id, 0, {
        let mut bad = site;
        bad.control = Some(exact_plan::StrId(p.strings.len() as u32));
        let invalid = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| bad.control(p)));
        (site.control(p), invalid.is_err())
    });
    observe!(editor_sizing, 22, sites::editor_sizing(p, n, &ty));
    observe!(
        literal_prop,
        12,
        sites::literal_prop(p, n, crate::vocab::PropId::Type)
    );
    observe!(button_box, 13, sites::button_box(p, n));
    observe!(dialog_block, 14, sites::dialog_block(p, n));
    observe!(popover_block, 15, sites::popover_block(p, n));
    observe!(table_part, 16, sites::table_part(p, n));
    observe!(form_control, 17, sites::form_control(p, n));
    observe!(button, 18, sites::button(p, n));
    observe!(progress, 19, sites::progress(p, n));
    observe!(timed_progress, 34, {
        let mut messages = vec![];
        sites::timed_progress(p, n, &mut |s, count| messages.push((s, count)));
        messages
    });
    observe!(needs_clips, 20, sites::needs_clips(p, n));
    observe!(bound_overflows, 8, sites::bound_overflows(p));
    observe!(
        bound_overflow,
        cp_bound_overflow,
        0,
        sites::bound_overflow(p, &vis)
    );
    observe!(
        axes,
        cp_sites_axes,
        0,
        sites::axes(Some(crate::CLIPS), p, n)
    );
    observe!(
        horizontal_ports,
        9,
        sites::horizontal_ports::<true>(p, &[2, 0, 0])
    );
    observe!(clip_axes, 21, sites::clip_axes(p, n));
    observe!(
        selected_layout_kind,
        29,
        sites::selected_layout_kind::<true, 0>(p, n)
    );
    observe!(
        needs_conditional_descriptions,
        10,
        tags::needs_conditional_descriptions(p)
    );
    observe!(conditional_scope, 26, tags::conditional_scope(p, r, "dl"));
    observe!(inspect, 36, {
        let mut messages = vec![];
        let flag = tags::inspect(p, r, None, &mut |_| false, &mut |s, count| {
            messages.push((s, count))
        });
        (flag, messages)
    });
    observe!(defaults, 35, {
        let mut rules = vec![];
        tags::defaults::<true>(p, r, &mut rules);
        rules
    });
    observe!(
        mount,
        cp_sites_mount,
        0,
        exact_core::CoreSession::new(7).turn(|turn| tags::mount(
            p,
            turn,
            exact_core::SlotId::initial(0),
            Some(&exact_plan::Value::str("dl"))
        ))
    );
    std::fs::write(std::env::var_os("CP_ENTRIES").unwrap(), results).unwrap();
    assert!(
        missing.is_empty(),
        "missing K returns {}",
        missing.join(",")
    );
}
