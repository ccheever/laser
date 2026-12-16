//! Rust oracle for shared/plan.lsrk's collection entry points. Builds
//! tests/collection.rs's Notes plan and declaration (copied below), makes
//! the declaration and plan changes listed in `cases`, and prints a K test
//! per case that opens Rust's plan bytes through the shared module, builds
//! the same declaration and must reproduce CollectionPlan::from_plan: its
//! envelope bytes and projected order, or its error, reason and Display.
//! The paged and account cases do the same for from_plan_paged and
//! from_plan_account.
//! A further test checks the workspace retry contract and one checks
//! encode_origin_order.
//!
//! It prints the tests without import lines; shared/check.py appends them
//! to plan_test.lsrk and adds the imports with publish.importing.
//!
//! usage: collection_fixture > body.lsrk
use exact_plan::{
    asm::Asm,
    builder::PlanBuilder,
    collection::{
        encode_origin_order, AccountPartition, CollectionPlan, Declaration, Error, Operation, Paging,
        Refusal, ServedPart, WriteSite, KEY_ASCENDING, ORIGIN, SERVED, SERVED_ORDER,
    },
    BindingKind, BindingsRow, FetchesId, FieldsId, Opcode, Plan, PlanError, RegionKind,
    RegionsId, SlotsId, StrId, TypeKind, TypesId, Value,
};
use std::num::NonZeroU32;

fn simple_served(source: FetchesId) -> ServedPart {
    ServedPart {
        source,
        second_key: None,
        field_pointers: Vec::new(),
    }
}

/// tests/collection.rs's notes_with, unchanged.
fn notes_with(maxima: bool, served: bool) -> (Plan, Declaration) {
    let mut b = PlanBuilder::new(1, 1);
    let string = b.primitive(TypeKind::String);
    b.primitive(TypeKind::Number);
    let shape = b.record("Note", &[("id", string), ("title", string)]);
    let key = FieldsId(b.plan().types[shape.0 as usize].fields.start);
    if maxima {
        b.list_with_maximum(shape, NonZeroU32::new(2));
    }
    let unit = b.constant(&Value::Unit);
    let failure = b.record(
        "Failure",
        &[("code", string), ("message", string), ("reason", string)],
    );
    let outcome = b.option(failure);
    let none = b.constant(&Value::Option(None));
    let result = b.slot("saved", outcome, none);
    let mutation_result = b.slot("response", outcome, none);
    b.mutation("response", mutation_result, failure);
    let bool_ty = b.primitive(TypeKind::Bool);
    let disabled = b.constant(&Value::Bool(false));
    let enabled = b.constant(&Value::Bool(true));
    let pending = b.slot("notes.pending", bool_ty, enabled);
    let current = b.slot("notes.current", bool_ty, disabled);
    let collection_failure = b.slot("notes.failure", outcome, none);
    let saved_pending = b.slot("saved.pending", bool_ty, disabled);
    let mut number_bytes = [0; 8];
    number_bytes[7] = Opcode::Unit as u8;
    let number = b.constant(&Value::Number(f64::from_le_bytes(number_bytes)));
    let pitch = b.constant(&Value::Number(48.0));
    b.string_enum(&["id".into()]);
    let root = b.node(0, None, None, 0, &[], &[], None);
    let list = b.node(
        4,
        Some(root),
        None,
        1,
        &[
            BindingsRow {
                kind: BindingKind::Prop,
                id: 37, // Virtualized
                expr: enabled,
                written: true,
            },
            BindingsRow {
                kind: BindingKind::Prop,
                id: 79, // Estimated item height
                expr: pitch,
                written: true,
            },
        ],
        &[],
        None,
    );
    b.region(RegionKind::When, Some(root), None, 0, disabled, unit, 2);
    let mut empty = Asm::new();
    empty.list(0);
    let empty = b.code(empty);
    let mut item_key = Asm::new();
    item_key.load_item(0).field(0);
    let item_key = b.code(item_key);
    let (region, _) = b.region(RegionKind::Each, Some(list), None, 0, empty, item_key, 1);
    b.region(RegionKind::Each, Some(root), None, 2, number, unit, 1);

    let draft_shape = b.record("NoteDraft", &[("title", string)]);
    let mut draft_code = Asm::new();
    draft_code.str(b.str("Draft")).record(draft_shape);
    let draft = b.code(draft_code);
    let mut edit_code = Asm::new();
    edit_code.str(b.str("id")).str(b.str("Edit")).record(shape);
    let edited = b.code(edit_code);
    let id = b.constant(&Value::str("id"));
    let mut action = Asm::new();
    action
        .str(StrId(0))
        .simple(Opcode::Pop)
        .simple(Opcode::Unit)
        .simple(Opcode::Pop);
    let body = b.code(action);
    let mut named_action = Asm::new();
    named_action
        .str(StrId(0))
        .simple(Opcode::Pop)
        .simple(Opcode::None)
        .simple(Opcode::Pop);
    let named_body = b.code(named_action);
    let sites = [
        ("add", Operation::Add, draft, None),
        ("save", Operation::Put, edited, Some(result)),
        ("remove", Operation::Remove, id, None),
    ]
    .map(|(name, operation, argument, result)| WriteSite {
        action: b.action(
            name,
            &[],
            if name == "add" {
                std::slice::from_ref(&mutation_result)
            } else {
                &[]
            },
            if result.is_some() { named_body } else { body },
        ),
        statement_offset: 6,
        operation,
        argument,
        result,
        pending: result.map(|_| saved_pending),
    });
    if served {
        let list = b.list(shape);
        let source = b.source("notes", &[], list);
        let (url, origin) = ("https://notes.test/all", "https://notes.test");
        b.fetch(source, "GET", url, origin, &[], &[], "", "", "");
        // A second source, of another type: no served declaration may name it.
        let flag = b.source("flag", &[], bool_ty);
        let (url, origin) = ("https://notes.test/flag", "https://notes.test");
        b.fetch(flag, "GET", url, origin, &[], &[], "", "", "");
    }
    (
        b.finish().unwrap(),
        Declaration {
            name: "notes".into(),
            shape,
            key,
            authority: if served { SERVED } else { ORIGIN },
            order: vec![KEY_ASCENDING],
            region,
            pitch: 48.0,
            pending,
            current,
            failure: collection_failure,
            sites: if served {
                Default::default()
            } else {
                Vec::from(sites).into()
            },
            entities: vec![String::new(); 2],
            served: served.then_some(simple_served(FetchesId(0))),
        },
    )
}

const REFUSALS: [&str; 24] = [
    "Count", "Name", "Authority", "Order", "Pitch", "Shape", "Key", "Region", "Action",
    "Statement", "Argument", "ResultSlot", "StatusSlot", "BodyGuard", "TooLarge", "NoPort",
    "ReplaceWhole", "SetFields", "AccountPolicy", "AccountSource", "AccountProjection",
    "AccountFetch", "Declaration", "Source",
];

/// A Debug name as the K tag constant (BadReference -> PLAN_BAD_REFERENCE).
fn tag(e: &PlanError) -> String {
    let debug = format!("{e:?}");
    let name: String = debug.chars().take_while(|c| c.is_alphanumeric()).collect();
    let mut out = String::from("PLAN");
    for c in name.chars() {
        if c.is_uppercase() {
            out.push('_');
        }
        out.push(c.to_ascii_uppercase());
    }
    out
}

fn literal(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes {
        s.push_str(&format!("\\x{b:02x}"));
    }
    s.push('"');
    s
}

fn none(id: Option<u32>) -> String {
    id.map_or("PLAN_NONE".into(), |v| v.to_string())
}

/// The declaration's text, sites, texts and parts as K statements, and
/// the PlanDeclaration expression over them.
fn declaration(d: &Declaration) -> (Vec<u8>, String, String) {
    let mut source = Vec::new();
    let put = |s: &[u8], source: &mut Vec<u8>| {
        let at = source.len();
        source.extend_from_slice(s);
        (at, s.len())
    };
    let mut k = String::new();
    let (name_at, name_len) = put(d.name.as_bytes(), &mut source);
    let (order_at, order_len) = put(&d.order, &mut source);
    for s in d.sites.iter() {
        k.push_str(&format!(
            "\tif not sites.push(PlanWriteSite(action: {}, statement_offset: {}, operation: {}, argument: PlanCode(offset: {}, len: {}), result: {}, pending: {})): return false\n",
            s.action.0, s.statement_offset, s.operation as u8, s.argument.offset, s.argument.len,
            none(s.result.map(|id| id.0)), none(s.pending.map(|id| id.0))
        ));
    }
    let mut texts = 0;
    let mut text = |s: &str, k: &mut String, source: &mut Vec<u8>| {
        let (at, len) = put(s.as_bytes(), source);
        k.push_str(&format!("\tif not texts.push(PlanText(offset: {at}, len: {len}, lent: true)): return false\n"));
        texts += 1;
    };
    for e in &d.entities {
        text(e, &mut k, &mut source);
    }
    let served = match &d.served {
        None => "PLAN_NONE".to_string(),
        Some(part) => {
            let start = d.entities.len();
            for p in &part.field_pointers {
                text(p, &mut k, &mut source);
            }
            k.push_str(&format!(
                "\tif not parts.push(PlanServedPart(source: {}, second_key: {}, field_pointers: PlanRange(start: {start}, len: {}))): return false\n",
                part.source.0, none(part.second_key.map(|id| id.0)), part.field_pointers.len()
            ));
            "0".to_string()
        }
    };
    let expr = format!(
        "PlanDeclaration(name: PlanText(offset: {name_at}, len: {name_len}, lent: true), shape: {}, key: {}, authority: {}, order: PlanBytes(offset: {order_at}, len: {order_len}), region: {}, pitch: {}, pending: {}, current: {}, failure: {}, sites: PlanWriteSites(rows: PlanRange(start: 0, len: {}), work: PLAN_NONE), entities: PlanRange(start: 0, len: {}), served: {served})",
        d.shape.0, d.key.0, d.authority, d.region.0, d.pitch.to_bits(), d.pending.0, d.current.0,
        d.failure.0, d.sites.len(), d.entities.len()
    );
    (source, k, expr)
}

/// The Notes plan with the host account resource `exactAccount` of a
/// record with fields; `fetch` adds a fetch from the sign-in source.
fn account_plan(fields: &[&str], fetch: bool) -> (Plan, Declaration) {
    let (plan, decl) = notes_with(false, false);
    let mut b = PlanBuilder::from_plan(plan);
    let string = b.primitive(TypeKind::String);
    let fields: Vec<(&str, TypesId)> = fields.iter().map(|f| (*f, string)).collect();
    let account = b.record("Account", &fields);
    b.resource("account", "exactAccount", &[], account, None);
    if fetch {
        let flag = b.primitive(TypeKind::Bool);
        let source = b.source("exactSignIn", &[], flag);
        let (url, origin) = ("https://notes.test/in", "https://notes.test");
        b.fetch(source, "GET", url, origin, &[], &[], "", "", "");
    }
    (b.finish().unwrap(), decl)
}

/// The served Notes plan with a third source, `pages`, whose rows are
/// at `/items` of its reply; its declaration is served from that fetch.
fn items_plan() -> (Plan, Declaration) {
    let (plan, mut decl) = notes_with(false, true);
    let shape = decl.shape;
    let mut b = PlanBuilder::from_plan(plan);
    let list = b.list(shape);
    let source = b.source("pages", &[], list);
    let (url, origin) = ("https://notes.test/pages", "https://notes.test");
    b.fetch(source, "GET", url, origin, &[], &[], "", "", "/items");
    decl.served = Some(simple_served(FetchesId(2)));
    (b.finish().unwrap(), decl)
}

/// How a case wraps from_plan: plain, paged (max pages and a body
/// cursor's pointer and query name) or account.
#[derive(Clone, Copy)]
enum Wrap {
    Plain,
    Paged(u16, Option<(&'static str, &'static str)>),
    Account,
}

/// plan_fixture_collect's wrap, paging and paging_text arguments.
fn wrapping(wrap: Wrap) -> String {
    match wrap {
        Wrap::Paged(max, cursor) => {
            let (pointer, query) = cursor.unwrap_or(("", ""));
            format!(
                "wrap: 1, paging: PlanPaging(next_kind: {}, cursor_pointer: PlanText(offset: 0, len: {}, lent: true), query_param: PlanText(offset: {}, len: {}, lent: true), max_pages: {max}), paging_text: {}",
                cursor.is_some() as u8, pointer.len(), pointer.len(), query.len(),
                literal(format!("{pointer}{query}").as_bytes())
            )
        }
        Wrap::Plain | Wrap::Account => format!(
            "wrap: {}, paging: PlanPaging(next_kind: 0, cursor_pointer: PlanText(offset: 0, len: 0, lent: true), query_param: PlanText(offset: 0, len: 0, lent: true), max_pages: 0), paging_text: b\"\"",
            if matches!(wrap, Wrap::Account) { 2 } else { 0 }
        ),
    }
}

/// The outcome arguments of plan_fixture_collect for Rust's answer.
fn outcome(result: &Result<(CollectionPlan, Vec<u8>), Error>) -> String {
    match result {
        Ok((plan, bytes)) => {
            let (projected, descending) =
                plan.projected_order().map_or(("PLAN_NONE".into(), false), |(f, d)| (f.0.to_string(), d));
            format!(
                "tag: 0, reason: 0, error: 0, shown: b\"\", a: b\"\", b: b\"\", c: b\"\", want: {}, projected: {projected}, descending: {descending}",
                literal(bytes)
            )
        }
        Err(e) => {
            let (tag_n, reason, nested) = match e {
                Error::Format(p) => (1, 0, Some(p)),
                Error::Collection { reason, .. } => {
                    let debug = format!("{reason:?}");
                    let name: String = debug.chars().take_while(|c| c.is_alphanumeric()).collect();
                    let at = REFUSALS.iter().position(|r| *r == name).unwrap() + 1;
                    let nested = match reason {
                        Refusal::Declaration(p) => Some(p),
                        _ => None,
                    };
                    (2, at, nested)
                }
                Error::ProductLinks { .. } => (3, 0, None),
            };
            let debug = nested.map_or(String::new(), |p| format!("{p:?}"));
            let mut labels: Vec<&str> = debug.split('"').skip(1).step_by(2).collect();
            assert!(labels.len() <= 3, "{debug}");
            labels.resize(3, "");
            format!(
                "tag: {tag_n}, reason: {reason}, error: {}, shown: {}, a: {}, b: {}, c: {}, want: b\"\", projected: 0, descending: false",
                nested.map_or("0".into(), tag),
                literal(e.to_string().as_bytes()),
                literal(labels[0].as_bytes()),
                literal(labels[1].as_bytes()),
                literal(labels[2].as_bytes())
            )
        }
    }
}

type Change = fn(&mut Plan, &mut Declaration);

fn main() {
    let plans: [(&str, bool, bool); 3] = [("NOTES", false, false), ("SERVED", false, true), ("MAXIMA", true, false)];
    let account = ["state", "subject", "error"];
    let mut k = String::new();
    k.push_str("// Generated by shared/oracle/collection_fixture.rs from Rust's exact_plan.\n");
    // (test, plan, open mode, edit K makes after opening: 0 none, 1 the
    // hatch, 2 a snapshot entry in the header; change)
    let cases: Vec<(&str, usize, u32, u32, Change)> = vec![
        ("notes", 0, 0, 0, |_, _| {}),
        ("descending", 0, 0, 0, |_, d| d.order = encode_origin_order(d.key, FieldsId(d.key.0 + 1), true)),
        ("title", 0, 0, 0, |_, d| d.order = encode_origin_order(d.key, FieldsId(d.key.0 + 1), false)),
        ("served", 1, 0, 0, |_, _| {}),
        ("maxima", 2, 0, 0, |_, _| {}),
        ("hatch", 0, 0, 1, |p, _| {
            p.add_hatch("lookup", 5);
        }),
        ("terminal", 0, 1, 0, |p, _| p.surface = "terminal".into()),
        ("snapshot", 0, 0, 2, |p, _| p.snapshot_entry = "snapshot".into()),
        ("name", 0, 0, 0, |_, d| d.name = String::new()),
        ("authority", 0, 0, 0, |_, d| d.authority = 7),
        ("order", 0, 0, 0, |_, d| d.order = vec![9]),
        ("pitch", 0, 0, 0, |_, d| d.pitch = 96.0),
        ("nan", 0, 0, 0, |_, d| d.pitch = f64::NAN),
        ("shape", 0, 0, 0, |_, d| d.shape = TypesId(999)),
        ("key", 0, 0, 0, |_, d| d.key = FieldsId(d.key.0 + 1)),
        ("key_missing", 0, 0, 0, |_, d| d.key = FieldsId(999)),
        ("region", 0, 0, 0, |_, d| d.region = RegionsId(0)),
        ("action", 0, 0, 0, |_, d| d.sites[0].action = exact_plan::ActionsId(999)),
        ("statement", 0, 0, 0, |_, d| d.sites[0].statement_offset = 1),
        ("repeat", 0, 0, 0, |_, d| d.sites[1].action = d.sites[0].action),
        ("result", 0, 0, 0, |_, d| {
            d.sites[1].result = None;
            d.sites[1].pending = None;
        }),
        ("status", 0, 0, 0, |_, d| d.pending = d.current),
        ("failure", 0, 0, 0, |_, d| d.failure = SlotsId(0)),
        ("argument", 0, 0, 0, |_, d| {
            let code = &mut d.sites[0].argument;
            code.offset += code.len - 1;
            code.len = 1;
        }),
        ("set", 0, 0, 0, |_, d| d.sites[1].operation = Operation::Set),
        ("entities", 0, 0, 0, |_, d| d.entities = vec!["x".into(); 3]),
        ("source", 1, 0, 0, |_, d| d.served = Some(simple_served(FetchesId(1)))),
        ("reply", 1, 0, 0, |_, d| d.order = vec![SERVED_ORDER]),
        ("written", 1, 0, 0, |_, d| {
            d.authority = ORIGIN;
        }),
        ("pointers", 1, 0, 0, |_, d| {
            d.served = Some(ServedPart {
                source: FetchesId(0),
                second_key: Some(FieldsId(d.key.0 + 1)),
                field_pointers: vec!["/title".into(), "/id".into()],
            })
        }),
        ("bad_pointer", 1, 0, 0, |_, d| {
            d.served = Some(ServedPart {
                source: FetchesId(0),
                second_key: None,
                field_pointers: vec!["title".into(), "".into()],
            })
        }),
    ];
    // (test, plan, wrap, change), plans 3 to 5 being the account plan,
    // one with a field outside the account projection, and one fetching
    // from a host account source, and plan 6 items_plan.
    let wrapped: Vec<(&str, usize, Wrap, Change)> = vec![
        ("paged_link", 1, Wrap::Paged(5, None), |_, _| {}),
        ("paged_cursor", 1, Wrap::Paged(5, Some(("/next", "cursor"))), |_, _| {}),
        ("paged_query", 1, Wrap::Paged(5, Some(("/next", "a b"))), |_, _| {}),
        ("items_cursor", 6, Wrap::Paged(5, Some(("/next", "cursor"))), |_, _| {}),
        ("items_inside", 6, Wrap::Paged(5, Some(("/items/next", "cursor"))), |_, _| {}),
        ("items_query", 6, Wrap::Paged(5, Some(("/next", "a b"))), |_, _| {}),
        ("items_link", 6, Wrap::Paged(5, None), |_, _| {}),
        ("paged_zero", 1, Wrap::Paged(0, None), |_, _| {}),
        ("paged_many", 1, Wrap::Paged(1001, None), |_, _| {}),
        ("paged_last", 1, Wrap::Paged(1000, None), |_, _| {}),
        ("paged_origin", 0, Wrap::Paged(5, None), |_, _| {}),
        ("paged_name", 1, Wrap::Paged(5, None), |_, d| d.name = String::new()),
        ("account", 3, Wrap::Account, |_, _| {}),
        ("account_missing", 0, Wrap::Account, |_, _| {}),
        ("account_projection", 4, Wrap::Account, |_, _| {}),
        ("account_fetch", 5, Wrap::Account, |_, _| {}),
        ("account_served", 1, Wrap::Account, |_, _| {}),
        ("account_name", 3, Wrap::Account, |_, d| d.name = String::new()),
    ];
    let mut base = Vec::new();
    for (name, maxima, served) in plans {
        let (plan, decl) = notes_with(maxima, served);
        k.push_str(&format!("const PLAN_FIXTURE_{name}: Slice[u8]={}\n", literal(&plan.encode())));
        base.push((plan, decl));
    }
    base.push(account_plan(&account, false));
    base.push(account_plan(&["state", "other"], false));
    base.push(account_plan(&account, true));
    base.push(items_plan());
    k.push('\n');
    let cases = cases.into_iter().map(|(test, which, mode, edit, change)| (test, which, mode, edit, Wrap::Plain, change));
    let wrapped = wrapped.into_iter().map(|(test, which, wrap, change)| (test, which, 0, 0, wrap, change));
    for (test, which, mode, edit, wrap, change) in cases.chain(wrapped) {
        let (mut plan, mut decl) = base[which].clone();
        let data = plan.encode();
        change(&mut plan, &mut decl);
        // K makes the hatch edit and the header's snapshot entry (which no
        // reader admits) after opening Rust's bytes; other plan changes are
        // in the bytes K opens.
        let opened = if edit != 0 { data } else { plan.encode() };
        let ordinary = plan.encode().len();
        let (source, statements, expr) = declaration(&decl);
        let result = match wrap {
            Wrap::Plain => CollectionPlan::from_plan(plan, decl),
            Wrap::Paged(max, cursor) => {
                let paging = Paging::new(max, cursor.map(|(p, q)| (p.into(), q.into())));
                CollectionPlan::from_plan_paged(plan, decl, &paging)
            }
            Wrap::Account => CollectionPlan::from_plan_account(plan, decl, &AccountPartition::keep_sealed()),
        };
        k.push_str(&format!(
            "pub fn test_plan_shared_collection_{test}() -> bool:\n\tfacets no_gc, fuel\n\tvar sites: Arena[PlanWriteSite]=arena_new(0)\n\tvar texts: Arena[PlanText]=arena_new(0)\n\tvar parts: Arena[PlanServedPart]=arena_new(0)\n{statements}\tlet d={expr}\n"
        ));
        k.push_str(&format!(
            "\treturn plan_fixture_collect(data: {}, mode: {mode}, edit: {edit}, ordinary: {ordinary}, source: {}, d:, sites:, parts:, texts:, {}, {})\n\n",
            literal(&opened),
            literal(&source),
            wrapping(wrap),
            outcome(&result)
        ));
    }
    // The workspace retry contract on the Notes plan.
    let (plan, decl) = base[0].clone();
    let ordinary = plan.encode().len();
    let (source, statements, expr) = declaration(&decl);
    let (_, want) = CollectionPlan::from_plan(plan, decl).unwrap();
    k.push_str(&format!(
        "pub fn test_plan_shared_collection_room() -> bool:\n\tfacets no_gc, fuel\n\tvar sites: Arena[PlanWriteSite]=arena_new(0)\n\tvar texts: Arena[PlanText]=arena_new(0)\n\tvar parts: Arena[PlanServedPart]=arena_new(0)\n{statements}\tlet d={expr}\n\treturn plan_fixture_room(source: {}, d:, sites:, parts:, texts:, ordinary: {ordinary}, want: {})\n\n",
        literal(&source),
        literal(&want)
    ));
    // encode_origin_order.
    k.push_str("pub fn test_plan_shared_collection_origin_order() -> bool:\n\tfacets no_gc, fuel\n");
    for (key, field, descending) in [(3u32, 3u32, false), (3, 3, true), (3, 4, false), (7, 2, true), (0, 4294967295, false)] {
        let bytes = encode_origin_order(FieldsId(key), FieldsId(field), descending);
        k.push_str(&format!(
            "\tvar o{key}_{field}_{descending}: Arena[u8]=arena_new(0)\n\tif not o{key}_{field}_{descending}.push(7): return false\n\tif not plan_collection_origin_order(key: {key}, field: {field}, descending: {descending}, edit dst: o{key}_{field}_{descending}): return false\n\tif o{key}_{field}_{descending}.at(0)!=7 or not plan_fixture_same(a: o{key}_{field}_{descending}, skip: 1, b: {}): return false\n",
            literal(&bytes)
        ));
    }
    k.push_str("\treturn true\n\n");
    print!("{k}");
}
