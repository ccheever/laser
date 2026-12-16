//! Rust oracle for shared/builder.lsrk. Prints (stdout) K tests without
//! their import lines; shared/check.py adds those with publish.importing.
//!
//! test_plan_shared_asm: one body through every Asm method; K must emit
//! Rust's bytes and positions and refuse a mismatched operand.
//! test_plan_shared_build: tests/format.rs's sample plan, with the type,
//! data and theme methods it lacks, built through the published builder.
//! Every ID, code range and data range must equal Rust's, the saved bytes
//! must equal `finish().encode()`, and a builder resumed from the result
//! must find Rust's IDs.
//! test_plan_shared_refusal: a dangling router must give Rust's first
//! refusal and leave dst unchanged; a second save refuses.
//!
//! usage: builder_fixture > body.lsrk
use exact_plan::asm::{Arg, Asm};
use exact_plan::builder::PlanBuilder;
use exact_plan::*;
use std::fmt::Write;
use std::num::NonZeroU32;

fn literal(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes {
        write!(s, "\\x{b:02x}").unwrap();
    }
    s.push('"');
    s
}

fn bits(n: f64) -> u64 {
    n.to_bits()
}

/// PlanError's variant as the K tag constant (BadReference -> PLAN_BAD_REFERENCE).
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

fn asm_test(k: &mut String) {
    let mut a = Asm::new();
    let p0 = a.position();
    a.number(1.5).bool(true).str(StrId(3)).load_slot(SlotsId(4)).load_derive(DerivesId(5));
    a.load_resource(ResourcesId(6)).load_param(7).load_item(8).load_index(9).load_bound(10);
    a.field(11).record(TypesId(12)).list(13).native_props(14).call(Stdlib::ToString);
    a.store_slot(SlotsId(15)).command(StrId(16), 17).send(MutationsId(18), StrId(19), 20);
    a.refresh(ResourcesId(21)).pending_resource(ResourcesId(22)).pending_mutation(MutationsId(23));
    a.failed_mutation(MutationsId(24)).failure_mutation(MutationsId(25)).failed_resource(ResourcesId(26));
    a.failure_resource(ResourcesId(27)).current_resource(ResourcesId(28));
    a.bind_local().load_local(29).drop_local();
    let p1 = a.position();
    let (l1, l2, l3, l4) = (a.label(), a.label(), a.label(), a.label());
    a.jump(l1);
    let placed_before = a.is_placed(l1);
    a.place(l1);
    let placed_after = a.is_placed(l1);
    a.jump_if_false(l2).jump_if_none(l3).each_item(Opcode::Map, l4);
    a.simple(Opcode::Add);
    a.place(l2).place(l3);
    a.op(Opcode::Send, &[Arg::Idx(31), Arg::Str(StrId(32)), Arg::U16(33)]);
    a.place(l4);
    let p2 = a.position();
    let bytes = a.finish();
    let call = Stdlib::ToString as u8;
    let (map, add, send) = (Opcode::Map as u8, Opcode::Add as u8, Opcode::Send as u8);
    write!(
        k,
        "pub fn test_plan_shared_asm() -> bool:
\tfacets no_gc, fuel
\tvar state=plan_asm_new()
\tvar dst: Arena[u8]=arena_new(0)
\tvar labels: Arena[u64]=arena_new(0)
\tvar patches: Arena[PlanCodePatch]=arena_new(0)
\tif plan_asm_position(dst)!={p0}: return false
\tif not plan_asm_number(state:, edit dst:, value: {n15}): return false
\tif not plan_asm_bool(state:, edit dst:, value: true): return false
\tif not plan_asm_str(state:, edit dst:, value: 3): return false
\tif not plan_asm_load_slot(state:, edit dst:, value: 4): return false
\tif not plan_asm_load_derive(state:, edit dst:, value: 5): return false
\tif not plan_asm_load_resource(state:, edit dst:, value: 6): return false
\tif not plan_asm_load_param(state:, edit dst:, value: 7): return false
\tif not plan_asm_load_item(state:, edit dst:, value: 8): return false
\tif not plan_asm_load_index(state:, edit dst:, value: 9): return false
\tif not plan_asm_load_bound(state:, edit dst:, value: 10): return false
\tif not plan_asm_field(state:, edit dst:, value: 11): return false
\tif not plan_asm_record(state:, edit dst:, value: 12): return false
\tif not plan_asm_list(state:, edit dst:, value: 13): return false
\tif not plan_asm_native_props(state:, edit dst:, value: 14): return false
\tif not plan_asm_call(state:, edit dst:, value: {call}): return false
\tif not plan_asm_store_slot(state:, edit dst:, value: 15): return false
\tif not plan_asm_command(state:, edit dst:, name: 16, n: 17): return false
\tif not plan_asm_send(state:, edit dst:, mutation: 18, source: 19, n: 20): return false
\tif not plan_asm_refresh(state:, edit dst:, value: 21): return false
\tif not plan_asm_pending_resource(state:, edit dst:, value: 22): return false
\tif not plan_asm_pending_mutation(state:, edit dst:, value: 23): return false
\tif not plan_asm_failed_mutation(state:, edit dst:, value: 24): return false
\tif not plan_asm_failure_mutation(state:, edit dst:, value: 25): return false
\tif not plan_asm_failed_resource(state:, edit dst:, value: 26): return false
\tif not plan_asm_failure_resource(state:, edit dst:, value: 27): return false
\tif not plan_asm_current_resource(state:, edit dst:, value: 28): return false
\tif not plan_asm_bind_local(state:, edit dst:): return false
\tif not plan_asm_load_local(state:, edit dst:, value: 29): return false
\tif not plan_asm_drop_local(state:, edit dst:): return false
\tif plan_asm_position(dst)!={p1}: return false
\tlet l1=plan_asm_label(edit state:, edit labels:)
\tlet l2=plan_asm_label(edit state:, edit labels:)
\tlet l3=plan_asm_label(edit state:, edit labels:)
\tlet l4=plan_asm_label(edit state:, edit labels:)
\tif not plan_asm_jump(edit state:, edit dst:, edit patches:, label: l1): return false
\tif plan_asm_is_placed(labels:, label: l1)!={placed_before}: return false
\tif not plan_asm_place(state:, dst:, edit labels:, label: l1): return false
\tif plan_asm_is_placed(labels:, label: l1)!={placed_after}: return false
\tif not plan_asm_jump_if_false(edit state:, edit dst:, edit patches:, label: l2): return false
\tif not plan_asm_jump_if_none(edit state:, edit dst:, edit patches:, label: l3): return false
\tif not plan_asm_each_item(edit state:, edit dst:, edit patches:, op: {map}, label: l4): return false
\tif not plan_asm_simple(state:, edit dst:, op: {add}): return false
\tif not plan_asm_place(state:, dst:, edit labels:, label: l2): return false
\tif not plan_asm_place(state:, dst:, edit labels:, label: l3): return false
\tlet before=dst.len
\tif plan_asm_op(state:, edit dst:, op: {send}, a: PlanArg(kind: 3, bits: 31), b: PlanArg(kind: 5, bits: 32), c: PlanArg(kind: 2, bits: 33)): return false
\tif dst.len!=before: return false
\tif not plan_asm_op(state:, edit dst:, op: {send}, a: PlanArg(kind: 7, bits: 31), b: PlanArg(kind: 5, bits: 32), c: PlanArg(kind: 2, bits: 33)): return false
\tif not plan_asm_place(state:, dst:, edit labels:, label: l4): return false
\tif plan_asm_position(dst)!={p2}: return false
\tif not plan_asm_finish(edit state:, edit dst:, labels:, patches:): return false
\tif plan_asm_finish(edit state:, edit dst:, labels:, patches:): return false
\treturn plan_fixture_same(a: dst, skip: 0, b: {bytes})

",
        n15 = bits(1.5),
        bytes = literal(&bytes),
    )
    .unwrap();
}

struct Sample {
    number: TypesId,
    string: TypesId,
    station: TypesId,
    stations: TypesId,
    maybe: TypesId,
    capped: TypesId,
    choice: TypesId,
    zero: Code,
    count: SlotsId,
    body: Code,
    doubled: DerivesId,
    arg: Code,
    res: ResourcesId,
    blob: Bytes,
    none: Bytes,
    inc: Code,
    tick: ActionsId,
    timer: TimersId,
    text: Code,
    root: NodesId,
    label: NodesId,
    caption: NodesId,
    caption_bindings: u32,
    cond: Code,
    unit: Code,
    region: RegionsId,
    arm: ArmsId,
    inner: NodesId,
    source: SourcesId,
    module: u32,
    tool: u32,
    accent: ThemeId,
    lookup: StrId,
}

fn sample(b: &mut PlanBuilder) -> Sample {
    let number = b.primitive(TypeKind::Number);
    let string = b.primitive(TypeKind::String);
    let station = b.record("Station", &[("id", string), ("name", string)]);
    let stations = b.list(station);
    let maybe = b.option(number);
    let capped = b.list_with_maximum(string, NonZeroU32::new(9));
    let choice = b.string_enum(&["north".to_string(), "south".to_string()]);
    let zero = b.constant(&Value::Number(0.0));
    let count = b.slot("count", number, zero);
    let mut body = Asm::new();
    body.load_slot(count).number(2.0).simple(Opcode::Mul);
    let body = b.code(body);
    let doubled = b.derive("doubled", number, body);
    let arg = b.constant(&Value::str("mv"));
    let initial = Value::list(vec![Value::record(vec![
        Value::str("mv"),
        Value::str("Mountain View"),
    ])]);
    let res = b.resource("nearby", "stations_near", &[arg], stations, Some(&initial));
    b.set_resource_initial_args(res, &[Value::str("mv")]);
    let blob = b.data(&Value::Number(7.0));
    let none = b.no_data();
    let mut inc = Asm::new();
    inc.load_slot(count).number(1.0).simple(Opcode::Add).store_slot(count);
    let inc = b.code(inc);
    let tick = b.action("tick", &[], &[count], inc);
    let timer = b.timer(1000, tick, false);
    let mut text = Asm::new();
    text.load_derive(doubled).call(Stdlib::ToString);
    let text = b.code(text);
    let root = b.node(0, None, None, 0, &[], &[], None);
    let label = b.node(
        1,
        Some(root),
        None,
        0,
        &[BindingsRow { kind: BindingKind::Prop, id: 0, expr: text, written: true }],
        &[(EventKind::Press, tick, &[])],
        None,
    );
    // contract/lower stages these rows in its own table and attaches them
    // (plan_builder_attach_bindings, then plan_builder_node_attached).
    let caption = b.node(
        1,
        Some(root),
        None,
        2,
        &[
            BindingsRow { kind: BindingKind::Prop, id: 3, expr: text, written: false },
            BindingsRow { kind: BindingKind::Style, id: 7, expr: text, written: true },
        ],
        &[(EventKind::Press, tick, &[])],
        None,
    );
    let caption_bindings = b.plan().nodes.get(caption.0 as usize).unwrap().bindings.start;
    let mut cond = Asm::new();
    cond.load_slot(count).number(3.0).simple(Opcode::Gt);
    let cond = b.code(cond);
    let unit = b.constant(&Value::Unit);
    let (region, arms) = b.region(RegionKind::When, Some(root), None, 1, cond, unit, 2);
    let inner = b.node(1, None, Some(arms[0]), 0, &[], &[], None);
    let source = b.source("weather", &[string], number);
    b.module(
        source,
        ("com.example.weather", "weather-package"),
        "declared weather",
        true,
        false,
        "request",
        "sync",
        "",
    );
    let module = b.plan().modules.len() as u32 - 1;
    b.tool(
        "lookup",
        "reads",
        [true, false, true],
        "Look up the weather",
        tick,
        [Some(doubled), None, None],
    );
    let tool = b.plan().tools.len() as u32 - 1;
    let accent = b.theme_token("accent", "color", "#123456", 1, &[]);
    let lookup = b.str("lookup");
    Sample {
        number, string, station, stations, maybe, capped, choice, zero, count, body, doubled, arg, res,
        blob, none, inc, tick, timer, text, root, label, caption, caption_bindings, cond, unit, region, arm: arms[0], inner, source,
        module, tool, accent, lookup,
    }
}

fn build_test(k: &mut String) {
    let mut b = PlanBuilder::new(0xdead_beef, 0x1234);
    let s = sample(&mut b);
    let plan = b.finish().unwrap();
    let bytes = plan.encode();
    let mut resumed = PlanBuilder::from_plan(plan);
    let again = resumed.str("lookup");
    let fresh = resumed.str("brand new");
    let number = resumed.primitive(TypeKind::Number);
    // Bool is a new type row, so resuming must have restored each
    // table's capacity for the append.
    let boolean = resumed.primitive(TypeKind::Bool);
    assert!(boolean.0 > number.0 && boolean.0 > s.string.0);
    let (tnum, tstr) = (TypeKind::Number as u8, TypeKind::String as u8);
    let tbool = TypeKind::Bool as u8;
    let (mul, add, gt) = (Opcode::Mul as u8, Opcode::Add as u8, Opcode::Gt as u8);
    let call = Stdlib::ToString as u8;
    let (prop, press, when) = (BindingKind::Prop as u8, EventKind::Press as u8, RegionKind::When as u8);
    let style = BindingKind::Style as u8;
    write!(
        k,
        "fn plan_fixture_code(a: PlanCode, offset, len: u32) -> bool:
\tfacets no_gc
\treturn a.offset==offset and a.len==len

fn plan_fixture_bytes(a: PlanBytes, offset, len: u32) -> bool:
\tfacets no_gc
\treturn a.offset==offset and a.len==len

pub fn test_plan_shared_build() -> bool:
\tfacets no_gc, fuel
\tvar b=plan_builder_empty()
\tvar header=plan_codec_empty_header()
\tvar tables: Arena[PlanTable]=arena_new(0)
\tvar cells: Arena[u64]=arena_new(0)
\tvar capacity: Arena[u32]=arena_new(0)
\tif not plan_builder_new(edit b:, edit header:, edit tables:, edit cells:, edit capacity:, kernel_schema_digest: {kernel}, compiler_identity: {compiler}): return false
\tvar session=PlanSession(last: 0)
\tvar pool=plan_strings_new(edit session:)
\tvar spans: Arena[PlanText]=arena_new(0)
\tvar text: Arena[u8]=arena_new(0)
\tvar index: Arena[u32]=arena_new(0)
\tvar keys: Arena[u32]=arena_new(0)
\tvar labels: Arena[u8]=arena_new(0)
\tvar code: Arena[u8]=arena_new(0)
\tvar bodies: Arena[PlanText]=arena_new(0)
\tvar links: Arena[u32]=arena_new(0)
\tvar bytes: Arena[u8]=arena_new(0)
\tvar pending: Arena[PlanText]=arena_new(0)
\tvar targets: Arena[u64]=arena_new(0)
\tvar saved: Arena[u8]=arena_new(0)
\tvar slots: Arena[PlanValuesSlot]=arena_new(0)
\tvar values: Arena[PlanValue]=arena_new(0)
\tvar no_labels: Arena[u64]=arena_new(0)
\tvar no_patches: Arena[PlanCodePatch]=arena_new(0)
\tlet number=plan_builder_primitive(edit b:, edit tables:, edit cells:, edit capacity:, edit keys:, edit pool:, edit spans:, edit text:, edit index:, kind: {tnum})
\tlet string=plan_builder_primitive(edit b:, edit tables:, edit cells:, edit capacity:, edit keys:, edit pool:, edit spans:, edit text:, edit index:, kind: {tstr})
\tif number!={number_id} or string!={string_id}: return false
\tvar names: Arena[PlanText]=arena_new(0)
\tvar types: Arena[u32]=arena_new(0)
\tif not names.push(PlanText(offset: 0, len: 2, lent: true)) or not names.push(PlanText(offset: 2, len: 4, lent: true)): return false
\tif not types.push(string) or not types.push(string): return false
\tlet station=plan_builder_record(edit b:, edit tables:, edit cells:, edit capacity:, edit keys:, edit pool:, edit spans:, edit text:, edit index:, name: b\"Station\", data: b\"idname\", names:, types:)
\tlet stations=plan_builder_list(edit b:, edit tables:, edit cells:, edit capacity:, edit keys:, edit pool:, edit spans:, edit text:, edit index:, elem: station)
\tlet maybe=plan_builder_option(edit b:, edit tables:, edit cells:, edit capacity:, edit keys:, edit pool:, edit spans:, edit text:, edit index:, elem: number)
\tlet capped=plan_builder_list_with_maximum(edit b:, edit tables:, edit cells:, edit capacity:, edit keys:, edit pool:, edit spans:, edit text:, edit index:, elem: string, maximum: 9)
\tvar choices: Arena[PlanText]=arena_new(0)
\tif not choices.push(PlanText(offset: 0, len: 5, lent: true)) or not choices.push(PlanText(offset: 5, len: 5, lent: true)): return false
\tlet choice=plan_builder_string_enum(edit b:, edit tables:, edit cells:, edit capacity:, edit keys:, edit pool:, edit spans:, edit text:, edit index:, data: b\"northsouth\", names: choices)
\tif station!={station} or stations!={stations} or maybe!={maybe} or capped!={capped} or choice!={choice}: return false
\tlet zero=plan_builder_constant(edit pool:, edit spans:, edit text:, edit index:, edit code:, edit bodies:, edit links:, slots:, values:, v: plan_value_number(0))
\tif not plan_fixture_code(a: zero, {zero}): return false
\tlet count=plan_builder_slot(edit tables:, edit cells:, edit capacity:, edit pool:, edit spans:, edit text:, edit index:, name: b\"count\", ty: number, init: zero)
\tif count!={count}: return false
\tvar s1=plan_asm_new()
\tvar a1: Arena[u8]=arena_new(0)
\tif not plan_asm_load_slot(state: s1, edit dst: a1, value: count) or not plan_asm_number(state: s1, edit dst: a1, value: {two}): return false
\tif not plan_asm_simple(state: s1, edit dst: a1, op: {mul}) or not plan_asm_finish(edit state: s1, edit dst: a1, labels: no_labels, patches: no_patches): return false
\tlet body=plan_builder_code(edit code:, edit bodies:, edit links:, body: a1)
\tif not plan_fixture_code(a: body, {body}): return false
\tlet doubled=plan_builder_derive(edit tables:, edit cells:, edit capacity:, edit pool:, edit spans:, edit text:, edit index:, name: b\"doubled\", ty: number, body:)
\tif doubled!={doubled}: return false
\tlet mv=plan_value_str(edit slots:, edit cells: values, s: b\"mv\")
\tlet arg=plan_builder_constant(edit pool:, edit spans:, edit text:, edit index:, edit code:, edit bodies:, edit links:, slots:, values:, v: mv)
\tif not plan_fixture_code(a: arg, {arg}): return false
\tvar exprs: Arena[PlanCode]=arena_new(0)
\tif not exprs.push(arg): return false
\tvar fields: Arena[PlanValue]=arena_new(0)
\tif not fields.push(plan_value_str(edit slots:, edit cells: values, s: b\"mv\")): return false
\tif not fields.push(plan_value_str(edit slots:, edit cells: values, s: b\"Mountain View\")): return false
\tvar items: Arena[PlanValue]=arena_new(0)
\tif not items.push(plan_value_record(edit slots:, edit cells: values, src: fields)): return false
\tlet initial=plan_value_list(edit slots:, edit cells: values, src: items)
\tlet res=plan_builder_resource(edit tables:, edit cells:, edit capacity:, edit pool:, edit spans:, edit text:, edit index:, edit bytes:, slots:, values:, name: b\"nearby\", source: b\"stations_near\", exprs:, ty: stations, has_initial: true, v: initial)
\tif res!={res}: return false
\tvar args: Arena[PlanValue]=arena_new(0)
\tif not args.push(plan_value_str(edit slots:, edit cells: values, s: b\"mv\")): return false
\tif not plan_builder_set_resource_initial_args(tables:, edit cells:, id: res, edit bytes:, slots:, values:, args:): return false
\tlet blob=plan_builder_data(edit bytes:, slots:, cells: values, v: plan_value_number({seven}))
\tif not plan_fixture_bytes(a: blob, {blob}): return false
\tif not plan_fixture_bytes(a: plan_builder_no_data(bytes), {none}): return false
\tvar s2=plan_asm_new()
\tvar a2: Arena[u8]=arena_new(0)
\tif not plan_asm_load_slot(state: s2, edit dst: a2, value: count) or not plan_asm_number(state: s2, edit dst: a2, value: {one}): return false
\tif not plan_asm_simple(state: s2, edit dst: a2, op: {add}) or not plan_asm_store_slot(state: s2, edit dst: a2, value: count): return false
\tif not plan_asm_finish(edit state: s2, edit dst: a2, labels: no_labels, patches: no_patches): return false
\tlet inc=plan_builder_code(edit code:, edit bodies:, edit links:, body: a2)
\tif not plan_fixture_code(a: inc, {inc}): return false
\tvar no_names: Arena[PlanText]=arena_new(0)
\tvar writes: FixedArray[u32,1]=fixed_new()
\twrites[0]=count
\tlet tick=plan_builder_action(edit tables:, edit cells:, edit capacity:, edit pool:, edit spans:, edit text:, edit index:, name: b\"tick\", data: b\"\", names: no_names, types: writes.as_slice().take(0), writes: writes.as_slice(), body: inc)
\tif tick!={tick}: return false
\tif plan_builder_timer(edit tables:, edit cells:, edit capacity:, edit pool:, edit spans:, edit text:, edit index:, edit code:, edit bodies:, edit links:, interval_ms: 1000, action: tick, once: false)!={timer}: return false
\tvar s3=plan_asm_new()
\tvar a3: Arena[u8]=arena_new(0)
\tif not plan_asm_load_derive(state: s3, edit dst: a3, value: doubled) or not plan_asm_call(state: s3, edit dst: a3, value: {call}): return false
\tif not plan_asm_finish(edit state: s3, edit dst: a3, labels: no_labels, patches: no_patches): return false
\tlet shown=plan_builder_code(edit code:, edit bodies:, edit links:, body: a3)
\tif not plan_fixture_code(a: shown, {text_code}): return false
\tvar no_items: Arena[PlanBindingsRow]=arena_new(0)
\tvar no_events: Arena[PlanHandlersRow]=arena_new(0)
\tvar no_exprs: Arena[PlanCode]=arena_new(0)
\tlet root=plan_builder_node(edit tables:, edit cells:, edit capacity:, node_type: 0, parent: PLAN_NONE, arm: PLAN_NONE, order: 0, items: no_items, events: no_events, exprs: no_exprs, surface: PLAN_NONE)
\tvar binds: Arena[PlanBindingsRow]=arena_new(0)
\tvar events: Arena[PlanHandlersRow]=arena_new(0)
\tif not binds.push(PlanBindingsRow(kind: PlanBindingKind(wire: {prop}), id: 0, expr: shown, written: true)): return false
\tif not events.push(PlanHandlersRow(event: PlanEventKind(wire: {press}), action: tick, args: PlanRange(start: 0, len: 0))): return false
\tlet label=plan_builder_node(edit tables:, edit cells:, edit capacity:, node_type: 1, parent: root, arm: PLAN_NONE, order: 0, items: binds, events:, exprs: no_exprs, surface: PLAN_NONE)
\tif root!={root} or label!={label}: return false
\tvar staged=plan_bindings_new()
\tvar staged_cells: Arena[u64]=arena_new(0)
\tif not plan_bindings_append(edit t: staged, edit cells: staged_cells, data: b\"\", value: PlanBindingsRow(kind: PlanBindingKind(wire: {prop}), id: 99, expr: shown, written: true), limit: PLAN_NONE): return false
\tif not plan_bindings_append(edit t: staged, edit cells: staged_cells, data: b\"\", value: PlanBindingsRow(kind: PlanBindingKind(wire: {prop}), id: 3, expr: shown, written: false), limit: PLAN_NONE): return false
\tif not plan_bindings_append(edit t: staged, edit cells: staged_cells, data: b\"\", value: PlanBindingsRow(kind: PlanBindingKind(wire: {style}), id: 7, expr: shown, written: true), limit: PLAN_NONE): return false
\tif plan_builder_attach_bindings(edit tables:, edit cells:, edit capacity:, staged:, staged_cells:, data: b\"\", part: PlanRange(start: 2, len: 2)).start!=PLAN_NONE: return false
\tlet attached=plan_builder_attach_bindings(edit tables:, edit cells:, edit capacity:, staged:, staged_cells:, data: b\"\", part: PlanRange(start: 1, len: 2))
\tif attached.start!={caption_bindings} or attached.len!=2: return false
\tif plan_builder_node_attached(edit tables:, edit cells:, edit capacity:, node_type: 1, parent: root, arm: PLAN_NONE, order: 2, bindings: PlanRange(start: attached.start, len: 3), events:, exprs: no_exprs, surface: PLAN_NONE)!=PLAN_NONE: return false
\tif plan_builder_node_attached(edit tables:, edit cells:, edit capacity:, node_type: 1, parent: root, arm: PLAN_NONE, order: 2, bindings: attached, events:, exprs: no_exprs, surface: PLAN_NONE)!={caption}: return false
\tvar s4=plan_asm_new()
\tvar a4: Arena[u8]=arena_new(0)
\tif not plan_asm_load_slot(state: s4, edit dst: a4, value: count) or not plan_asm_number(state: s4, edit dst: a4, value: {three}): return false
\tif not plan_asm_simple(state: s4, edit dst: a4, op: {gt}) or not plan_asm_finish(edit state: s4, edit dst: a4, labels: no_labels, patches: no_patches): return false
\tlet cond=plan_builder_code(edit code:, edit bodies:, edit links:, body: a4)
\tif not plan_fixture_code(a: cond, {cond}): return false
\tlet unit=plan_builder_constant(edit pool:, edit spans:, edit text:, edit index:, edit code:, edit bodies:, edit links:, slots:, values:, v: plan_value_unit())
\tif not plan_fixture_code(a: unit, {unit}): return false
\tvar arms=PlanRange(start: 0, len: 0)
\tlet region=plan_builder_region(edit tables:, edit cells:, edit capacity:, kind: PlanRegionKind(wire: {when}), parent: root, arm: PLAN_NONE, order: 1, subject: cond, key: unit, arm_count: 2, edit arms:)
\tif region!={region} or arms.start!={arm} or arms.len!=2: return false
\tif plan_builder_node(edit tables:, edit cells:, edit capacity:, node_type: 1, parent: PLAN_NONE, arm: arms.start, order: 0, items: no_items, events: no_events, exprs: no_exprs, surface: PLAN_NONE)!={inner}: return false
\tvar params: FixedArray[u32,1]=fixed_new()
\tparams[0]=string
\tlet source=plan_builder_source(edit tables:, edit cells:, edit capacity:, edit pool:, edit spans:, edit text:, edit index:, name: b\"weather\", params: params.as_slice(), ty: number)
\tif source!={source}: return false
\tif plan_builder_module(edit tables:, edit cells:, edit capacity:, edit pool:, edit spans:, edit text:, edit index:, source:, extension: b\"com.example.weather\", package: b\"weather-package\", declared: b\"declared weather\", send: true, live: false, request: b\"request\", sync: b\"sync\", substitute: b\"\")!={module}: return false
\tif plan_builder_tool(edit tables:, edit cells:, edit capacity:, edit pool:, edit spans:, edit text:, edit index:, name: b\"lookup\", consequence: b\"reads\", additive: true, idempotent: false, closed: true, description: b\"Look up the weather\", action: tick, returns: doubled, fails: PLAN_NONE, available: PLAN_NONE)!={tool}: return false
\tvar no_slices: Arena[PlanText]=arena_new(0)
\tif plan_builder_theme_token(edit b:, edit tables:, edit cells:, edit capacity:, edit pool:, edit spans:, edit text:, edit index:, edit pending:, edit targets:, edit saved:, name: b\"accent\", role: b\"color\", value: b\"#123456\", kind: 1, data: b\"\", slices: no_slices)!={accent}: return false
\tif plan_builder_str(edit pool:, edit spans:, edit text:, edit index:, s: b\"lookup\")!={lookup}: return false
\tvar scratch: FixedArray[u32,64]=fixed_new()
\tvar dst: Arena[u8]=arena_new(0)
\tif not dst.push(7): return false
\tvar short: FixedArray[u32,1]=fixed_new()
\tlet refused=plan_builder_save(edit b:, edit tables:, edit cells:, edit capacity:, edit pool:, edit spans:, edit text:, edit index:, edit pending:, edit targets:, edit saved:, header:, labels:, bytes:, code:, edit scratch: short.as_mut_slice(), edit dst:)
\tif refused.tag!=PLAN_CAPACITY or refused.x<=1 or refused.y!=1 or dst.len!=1 or b.finished: return false
\tlet e=plan_builder_save(edit b:, edit tables:, edit cells:, edit capacity:, edit pool:, edit spans:, edit text:, edit index:, edit pending:, edit targets:, edit saved:, header:, labels:, bytes:, code:, edit scratch: scratch.as_mut_slice(), edit dst:)
\tif e.tag!=PLAN_OK or not plan_fixture_same(a: dst, skip: 1, b: {saved}): return false
\tvar again=plan_builder_empty()
\tvar capacity2: Arena[u32]=arena_new(0)
\tvar index2: Arena[u32]=arena_new(0)
\tvar keys2: Arena[u32]=arena_new(0)
\tvar bodies2: Arena[PlanText]=arena_new(0)
\tvar links2: Arena[u32]=arena_new(0)
\tif not plan_builder_from_plan(edit b: again, tables:, cells:, edit capacity: capacity2, pool:, spans:, text:, edit index: index2, bodies: bodies2, links: links2): return false
\tif plan_builder_str(edit pool:, edit spans:, edit text:, edit index: index2, s: b\"lookup\")!={again_id}: return false
\tif plan_builder_str(edit pool:, edit spans:, edit text:, edit index: index2, s: b\"brand new\")!={fresh_id}: return false
\tif plan_builder_primitive(edit b: again, edit tables:, edit cells:, edit capacity: capacity2, edit keys: keys2, edit pool:, edit spans:, edit text:, edit index: index2, kind: {tnum})!={resumed_number}: return false
\treturn plan_builder_primitive(edit b: again, edit tables:, edit cells:, edit capacity: capacity2, edit keys: keys2, edit pool:, edit spans:, edit text:, edit index: index2, kind: {tbool})=={resumed_bool}

",
        kernel = 0xdead_beefu64,
        compiler = 0x1234u64,
        number_id = s.number.0,
        string_id = s.string.0,
        station = s.station.0,
        stations = s.stations.0,
        maybe = s.maybe.0,
        capped = s.capped.0,
        choice = s.choice.0,
        zero = format!("offset: {}, len: {}", s.zero.offset, s.zero.len),
        count = s.count.0,
        two = bits(2.0),
        body = format!("offset: {}, len: {}", s.body.offset, s.body.len),
        doubled = s.doubled.0,
        arg = format!("offset: {}, len: {}", s.arg.offset, s.arg.len),
        res = s.res.0,
        seven = bits(7.0),
        blob = format!("offset: {}, len: {}", s.blob.offset, s.blob.len),
        none = format!("offset: {}, len: {}", s.none.offset, s.none.len),
        one = bits(1.0),
        inc = format!("offset: {}, len: {}", s.inc.offset, s.inc.len),
        tick = s.tick.0,
        timer = s.timer.0,
        text_code = format!("offset: {}, len: {}", s.text.offset, s.text.len),
        root = s.root.0,
        label = s.label.0,
        caption = s.caption.0,
        caption_bindings = s.caption_bindings,
        three = bits(3.0),
        cond = format!("offset: {}, len: {}", s.cond.offset, s.cond.len),
        unit = format!("offset: {}, len: {}", s.unit.offset, s.unit.len),
        region = s.region.0,
        arm = s.arm.0,
        inner = s.inner.0,
        source = s.source.0,
        module = s.module,
        tool = s.tool,
        accent = s.accent.0,
        lookup = s.lookup.0,
        saved = literal(&bytes),
        again_id = again.0,
        fresh_id = fresh.0,
        resumed_number = number.0,
        resumed_bool = boolean.0,
    )
    .unwrap();
}

fn refusal_test(k: &mut String) {
    let mut b = PlanBuilder::new(1, 2);
    b.set_router(SlotsId(5));
    let first = b.finish().unwrap_err();
    write!(
        k,
        "pub fn test_plan_shared_refusal() -> bool:
\tfacets no_gc, fuel
\tvar b=plan_builder_empty()
\tvar header=plan_codec_empty_header()
\tvar tables: Arena[PlanTable]=arena_new(0)
\tvar cells: Arena[u64]=arena_new(0)
\tvar capacity: Arena[u32]=arena_new(0)
\tif not plan_builder_new(edit b:, edit header:, edit tables:, edit cells:, edit capacity:, kernel_schema_digest: 1, compiler_identity: 2): return false
\tif not plan_builder_set_router(edit header:, slot: 5): return false
\tvar session=PlanSession(last: 0)
\tvar pool=plan_strings_new(edit session:)
\tvar spans: Arena[PlanText]=arena_new(0)
\tvar text: Arena[u8]=arena_new(0)
\tvar index: Arena[u32]=arena_new(0)
\tvar labels: Arena[u8]=arena_new(0)
\tvar code: Arena[u8]=arena_new(0)
\tvar bytes: Arena[u8]=arena_new(0)
\tvar pending: Arena[PlanText]=arena_new(0)
\tvar targets: Arena[u64]=arena_new(0)
\tvar saved: Arena[u8]=arena_new(0)
\tvar scratch: FixedArray[u32,64]=fixed_new()
\tvar dst: Arena[u8]=arena_new(0)
\tif not dst.push(7): return false
\tlet e=plan_builder_save(edit b:, edit tables:, edit cells:, edit capacity:, edit pool:, edit spans:, edit text:, edit index:, edit pending:, edit targets:, edit saved:, header:, labels:, bytes:, code:, edit scratch: scratch.as_mut_slice(), edit dst:)
\tif e.tag!={first} or dst.len!=1: return false
\tlet second=plan_builder_save(edit b:, edit tables:, edit cells:, edit capacity:, edit pool:, edit spans:, edit text:, edit index:, edit pending:, edit targets:, edit saved:, header:, labels:, bytes:, code:, edit scratch: scratch.as_mut_slice(), edit dst:)
\treturn second.tag==PLAN_INVALID and dst.len==1

",
        first = tag(&first),
    )
    .unwrap();
}

fn main() {
    let mut k = String::new();
    k.push_str("// Generated by shared/oracle/builder_fixture.rs from Rust's exact_plan.\n");
    k.push_str(
        "fn plan_fixture_same(a: Arena[u8], skip: u32, b: Slice[u8]) -> bool:
\tfacets no_gc, fuel
\tif a.len<skip or a.len-skip!=b.len: return false
\tfor i in 0..<b.len:
\t\tif a.at(skip+i)!=b[i]: return false
\treturn true

",
    );
    asm_test(&mut k);
    build_test(&mut k);
    refusal_test(&mut k);
    print!("{k}");
}
