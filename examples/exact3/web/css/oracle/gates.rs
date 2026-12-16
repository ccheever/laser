#![allow(dead_code)]
extern crate self as exact_plan;
extern crate self as exact_plan_kernel_helpers;
use std::collections::{BTreeMap, BTreeSet};
mod k {
    include!("webcss.rs");
}
mod file_map;
use css_sheet::Sheet;
use motion::Motion;
mod census {
    pub(super) type Census = super::Census;
}
mod plan {
    pub(super) type Plan = super::Plan;
}
struct Build {
    development: bool,
    fragment: Option<()>,
}
mod grouped {
    pub fn selected(_: &super::Plan) -> bool {
        false
    }
}
mod routes {
    pub mod split {
        pub fn selected(_: &crate::Plan) -> bool {
            false
        }
    }
}
struct Census {
    css_sheet: Sheet,
    css_sheet_used: Option<BTreeSet<usize>>,
    development: bool,
    pointer: viewport_pointer::Sheet,
    split_regions: bool,
    motion: Motion,
}
struct Facts {
    motion: Motion,
    part_rules: std::cell::RefCell<BTreeSet<String>>,
}
#[derive(Copy, Clone)]
enum EventKind {
    Photo = 15,
}
struct Handler {
    event: EventKind,
}
#[derive(PartialEq)]
enum BindingKind {
    Style,
    Prop,
}
enum PropId {
    Dataset = 219,
}
mod expr {
    pub struct Scope;
}
impl Census {
    fn expression(&mut self, _: &Plan, _: crate::Code, _: &expr::Scope, _: &str) -> String {
        "a.λ[0]".into()
    }
}
type BindingsRow = Row;
mod bindings {
    use super::*;
    pub fn value(
        _: &Plan,
        _: crate::Code,
        _: &expr::Scope,
        _: BindingsId,
        _: String,
        _: &mut Census,
    ) -> Result<String, String> {
        unreachable!()
    }
}
#[derive(Clone, Copy)]
struct NodesId(u32);
struct BindingsId(u32);
struct Row {
    kind: BindingKind,
    id: u16,
    expr: Code,
    body: Code,
    owner: Option<NodesId>,
    unsettled: bool,
    ty: NodesId,
}
#[derive(Clone, Copy)]
struct Code {
    offset: u32,
    len: u32,
}
struct Plan {
    strings: Vec<String>,
    facts: Facts,
    handlers: Vec<Handler>,
    code: Vec<u8>,
    derives: Vec<Row>,
    bindings: Vec<Row>,
}
impl Plan {
    fn binding(&self, id: BindingsId) -> &Row {
        &self.bindings[id.0 as usize]
    }
}
// INSERT_STYLES
mod plan_view {
    pub struct View {
        pub nodes: Vec<u32>,
        pub strs: Vec<u32>,
        pub text: Vec<u8>,
        pub bindings: Vec<u32>,
        pub regions: Vec<u32>,
        pub arms: Vec<u32>,
    }
    pub fn view(_: &super::Plan) -> View {
        View {
            strs: vec![0, 13],
            text: b"exact-gesture".to_vec(),
            nodes: vec![0, u32::MAX, u32::MAX, 0, 0, 1, 0, 0],
            bindings: vec![1, 6, 0, 1, 1],
            regions: vec![],
            arms: vec![],
        }
    }
}
mod regions {
    pub struct Document {
        pub activation: std::ops::Range<usize>,
        pub shape_bytes: usize,
    }
    impl Document {
        pub fn remap_ranges(&mut self, _: &impl Fn(usize) -> usize) {
            unreachable!()
        }
    }
}
mod mode {
    pub fn changing(_: &super::Plan) -> bool {
        false
    }
}
mod window_mode {
    pub fn enabled(_: &super::Plan) -> bool {
        false
    }
}
mod bridge {
    pub fn tuples(_: &super::Plan) -> u32 {
        1
    }
}
mod lowering {
    pub enum Expr {
        Text(()),
    }
    pub struct Lowered {
        pub value: Expr,
    }
    pub fn lower(_: &super::Plan, _: crate::Code) -> Result<Lowered, ()> {
        unreachable!()
    }
}
mod viewport_pointer {
    pub struct Sheet;
    impl Sheet {
        pub fn binding(&self, _: u32) -> bool {
            false
        }
    }
}

thread_local! {static RETURNS:std::cell::RefCell<BTreeSet<&'static str>>=Default::default();}
fn returned<T, E>(name: &'static str, answer: Result<T, E>) -> Result<T, E> {
    if answer.is_ok() {
        RETURNS.with(|s| s.borrow_mut().insert(name));
    }
    answer
}
// INSERT_ADAPTER
// Compile a separate control for each adapter entry. Even a bypass
// that supplies the right Rust answer must fail the observation check.
macro_rules! probe {
    ($entry:ident, [$($call:ident),+], $expr:expr, $want:expr) => {{
        RETURNS.with(|s|s.borrow_mut().clear());
        let want=$want;
        let got=if SKIP==Entry::$entry as usize {want.clone()}else{$expr};
        assert_eq!(got,want,"oracle mismatch for {}",stringify!($entry));
        $(assert!(RETURNS.with(|s|s.borrow().contains(stringify!($call))),
            "missing K return for {} ({})",stringify!($entry),stringify!($call));)+
        got
    }};
}
fn exercise<const SKIP: usize>() {
    // INSERT_VECTORS
    let mut plan = Plan {
        strings: vec![format!("{}λ", "a".repeat((1 << 20) - 1))],
        facts: Facts {
            motion: Motion::default(),
            part_rules: Default::default(),
        },
        handlers: vec![Handler {
            event: EventKind::Photo,
        }],
        code: vec![255],
        derives: vec![],
        bindings: vec![Row {
            id: 62,
            kind: BindingKind::Style,
            expr: Code { offset: 0, len: 1 },
            body: Code { offset: 0, len: 1 },
            owner: None,
            unsettled: false,
            ty: NodesId(0),
        }],
    };
    use css_sheet::*;
    probe!(
        fmt_css_num,
        [web_css_number],
        fmt_css_num(f64::from_bits(bits)),
        number.to_string()
    );
    probe!(
        fold_js_style_parts,
        [web_css_fold],
        fold_js_style_parts(vec!["\r\"a\"\r".into(), "\"b\"".into()]),
        vec![folded.to_string()]
    );
    probe!(
        normalize_css,
        [web_css_normalize],
        normalize_css(prefix, body, &BTreeSet::new()),
        normal.to_string()
    );
    let mut census = Census {
        css_sheet: Sheet::default(),
        css_sheet_used: None,
        development: false,
        pointer: viewport_pointer::Sheet,
        split_regions: false,
        motion: Motion::default(),
    };
    let sheet = &mut census.css_sheet;
    let options = Build {
        development: false,
        fragment: None,
    };
    probe!(default, [web_css_capacity], Sheet::default().enabled, false);
    probe!(
        init_for_build,
        [web_css_init, web_css_enabled],
        {
            sheet.init_for_build(&plan, &options, false, false, false);
            sheet.enabled
        },
        true
    );
    plan.strings.push("\x1d".into());
    probe!(
        init,
        [web_css_init, web_css_enabled],
        {
            sheet.init(&plan, true);
            sheet.enabled
        },
        false
    );
    plan.strings.pop();
    sheet.init(&plan, true);
    probe!(
        can_share_class,
        [web_css_view_share],
        can_share_class(&plan, NodesId(0), &census),
        expected_site.2
    );
    let ptr = &census.pointer;
    probe!(
        dynamic_style_ids,
        [web_css_requests, web_css_view_site],
        !dynamic_style_ids(&plan, 0, "a", ptr).is_empty(),
        expected_site.1
    );
    probe!(
        can_hoist_site,
        [web_css_requests, web_css_view_site],
        can_hoist_site(&plan, 0, "a", ptr),
        expected_site.0 == 1
    );
    probe!(
        can_hoist_prefix,
        [web_css_requests, web_css_view_site],
        can_hoist_prefix(&plan, 0, "a", ptr),
        expected_site.0 == 2
    );
    let mut attrs = vec![];
    probe!(
        emit_js_style_attrs,
        [
            web_css_view_share,
            web_css_requests,
            web_css_view_site,
            web_css_js
        ],
        {
            Sheet::emit_js_style_attrs(
                &plan,
                0,
                "a",
                &mut census,
                vec!["\"color:red;\"".into()],
                0,
                vec!["\"blue\"".into(), "\"yellow\"".into()],
                false,
                &mut attrs,
            );
            attrs
        },
        vec![js_attr_want.to_string()]
    );
    let sheet = &mut census.css_sheet;
    sheet.init(&plan, true);
    let mut layout = String::new();
    probe!(
        apply_doc,
        [web_css_apply, web_css_enabled],
        {
            sheet.apply_doc(&mut layout, false, false, false, false);
            layout
        },
        source[..3].to_string()
    );
    probe!(
        html_attr,
        [web_css_attr],
        sheet.html_attr("x"),
        tokens[0].to_string()
    );
    probe!(
        js_attr,
        [web_css_attr],
        sheet.js_attr("x", None),
        tokens[1].to_string()
    );
    let snap = probe!(
        snapshot_uses,
        [web_css_count, web_css_snapshot],
        sheet.snapshot_uses(),
        vec![before]
    );
    probe!(
        html_prefix_attr,
        [web_css_attr],
        sheet.html_prefix_attr("x"),
        tokens[2].to_string()
    );
    probe!(
        js_prefix_attr,
        [web_css_attr],
        sheet.js_prefix_attr("x", None),
        tokens[3].to_string()
    );
    let changes = probe!(
        diff_uses,
        [web_css_count, web_css_diff],
        sheet.diff_uses(&snap),
        vec![(0, change)]
    );
    probe!(next_doc, [web_css_next], sheet.next_doc(), ());
    probe!(
        replay_uses,
        [web_css_replay],
        {
            sheet.replay_uses(&changes);
            sheet.snapshot_uses()
        },
        vec![uses]
    );
    let mut data = BTreeMap::from([("one".into(), start..source.len())]);
    let mut files = BTreeMap::from([("one".into(), source.as_bytes().to_vec())]);
    probe!(
        finalize_files,
        [web_css_finalize, web_css_publish],
        {
            sheet.finalize_files(&mut files, &mut BTreeMap::new(), &mut data);
            (files["one"].clone(), data["one"].clone())
        },
        (want.as_bytes().to_vec(), updated)
    );
    sheet.init(&plan, true);
    for css in ["color:red;", "color:blu;", "box-shadow:<&'\";"] {
        for _ in 0..5 {
            sheet.html_attr(css);
        }
    }
    probe!(finalize, [web_css_finalize], sheet.finalize(), ());
    let mut used = BTreeSet::new();
    probe!(
        resolve,
        [web_css_resolve],
        sheet.resolve(input, &allowed, &mut used),
        resolved.to_string()
    );
    assert_eq!(used, allowed);
    probe!(
        rules_css,
        [web_css_rules],
        sheet.rules_css(&used),
        rules.to_string()
    );
    probe!(
        rules_pairs,
        [web_css_rules],
        sheet.rules_pairs(&used),
        pairs
    );
    probe!(
        is_motion_event,
        [web_css_motion_event],
        motion::is_motion_event(EventKind::Photo),
        true
    );
    let detected = Motion::detect(&plan);
    probe!(enabled, [web_css_motion_enabled], detected.enabled(), true);
    let handlers = std::mem::take(&mut plan.handlers);
    plan.bindings[0].id = 219;
    plan.bindings[0].kind = BindingKind::Prop;
    plan.code = vec![255, 40, 2, 0, 0, 0, 0];
    plan.bindings[0].expr = Code { offset: 0, len: 7 };
    assert!(!Motion::detect(&plan).enabled);
    plan.bindings[0].expr = Code { offset: 1, len: 6 };
    probe!(
        detect,
        [
            web_events_view_declares,
            web_css_motion_detect,
            web_css_motion_enabled
        ],
        Motion::detect(&plan).enabled,
        true
    );
    plan.handlers = handlers;
    plan.bindings[0].id = 62;
    plan.bindings[0].kind = BindingKind::Style;
    plan.bindings[0].expr = Code { offset: 0, len: 1 };
    probe!(
        fix,
        [web_motion_emit],
        motion::fix().into_bytes(),
        include_bytes!("fix.bin").to_vec()
    );
    probe!(
        helper,
        [web_motion_emit],
        motion::helper().into_bytes(),
        include_bytes!("helper.bin").to_vec()
    );
    probe!(
        dynamic_style,
        [web_css_motion_kind, web_css_motion_style],
        motion::dynamic_style(
            &plan,
            BindingsId(0),
            &plan.bindings[0],
            &expr::Scope,
            true,
            &mut census,
            "a"
        )
        .unwrap(),
        Some(style.to_string())
    );
    let mut hashes = BTreeMap::new();
    probe!(
        motion_init,
        [web_css_motion_request, web_css_motion_publish],
        {
            Motion::init(
                std::path::Path::new("."),
                &mut plan,
                &mut census,
                &mut files,
                &mut hashes,
            )
            .unwrap();
            (
                files["exact-motion.mjs"].clone(),
                files["motion.wasm"].clone(),
                hashes["\0motion.wasm"].clone(),
            )
        },
        (
            include_bytes!("js.bin").to_vec(),
            b"abc".to_vec(),
            digest.to_vec()
        )
    );
    assert_eq!(files["one"], want.as_bytes());
    probe!(
        runtime,
        [web_motion_emit],
        motion::runtime(&plan).into_bytes(),
        include_bytes!("runtime.bin").to_vec()
    );
    assert!(plan
        .facts
        .part_rules
        .borrow()
        .contains(std::str::from_utf8(include_bytes!("rule.bin")).unwrap()));
    probe!(
        need,
        [web_css_motion_need],
        motion::missing(motion::need(false)),
        first.to_string()
    );
    probe!(
        seen,
        [web_css_motion_seen],
        motion::missing(motion::seen(motion::need(false), 0, first.as_bytes())),
        second.to_string()
    );
    probe!(
        missing,
        [web_css_motion_missing],
        motion::missing(motion::need(false)),
        first.to_string()
    );
    println!("matched");
}
// INSERT_CONTROLS
