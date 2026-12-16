//! Rust oracle for shared/plan.lsrk. Builds tests/format.rs's sample plan
//! with a source, a module and a tool added, applies the Plan edits
//! contract/cli makes (set_tool_face, set_module_substitute, add_hatch,
//! add_view), and prints a K test module (stdout) that opens Rust's bytes
//! through the shared module, makes the same edits and must reproduce
//! Rust's strings, validation answers and encoded bytes.
//!
//! It prints the tests without import lines; shared/check.py adds them
//! with publish.importing.
//!
//! usage: plan_fixture > body.lsrk
use exact_plan::asm::Asm;
use exact_plan::builder::PlanBuilder;
use exact_plan::{
    ActionsId, BindingKind, BindingsRow, EventKind, Opcode, Plan, PlanError, RegionKind, Stdlib, TypeKind, Value,
};

fn sample() -> Plan {
    let mut b = PlanBuilder::new(0xdead_beef, 0x1234);
    let number = b.primitive(TypeKind::Number);
    let string = b.primitive(TypeKind::String);
    let station = b.record("Station", &[("id", string), ("name", string)]);
    let stations = b.list(station);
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
    let mut inc = Asm::new();
    inc.load_slot(count)
        .number(1.0)
        .simple(Opcode::Add)
        .store_slot(count);
    let inc = b.code(inc);
    let tick = b.action("tick", &[], &[count], inc);
    b.timer(1000, tick, false);
    let mut text = Asm::new();
    text.load_derive(doubled).call(Stdlib::ToString);
    let text = b.code(text);
    let root = b.node(0, None, None, 0, &[], &[], None);
    let _label = b.node(
        1,
        Some(root),
        None,
        0,
        &[BindingsRow {
            kind: BindingKind::Prop,
            id: 0,
            expr: text,
            written: true,
        }],
        &[(EventKind::Press, tick, &[])],
        None,
    );
    let mut cond = Asm::new();
    cond.load_slot(count).number(3.0).simple(Opcode::Gt);
    let cond = b.code(cond);
    let unit = b.constant(&Value::Unit);
    let (_region, arms) = b.region(RegionKind::When, Some(root), None, 1, cond, unit, 2);
    b.node(1, None, Some(arms[0]), 0, &[], &[], None);
    // The rows contract/cli reads and edits: a module of a source, a tool.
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
    b.tool(
        "lookup",
        "reads",
        [true, false, true],
        "Look up the weather",
        tick,
        [Some(doubled), None, None],
    );
    b.finish().unwrap()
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

fn literal(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes {
        s.push_str(&format!("\\x{b:02x}"));
    }
    s.push('"');
    s
}

fn main() {
    let original = sample();
    let before = original.encode();
    assert_eq!(Plan::decode(&before).unwrap().encode(), before);
    let mut edited = Plan::decode(&before).unwrap();
    edited.set_tool_face(0, "{\"intents\":[\"lookup\"]}");
    edited.set_module_substitute(0, "{\"weather\":\"sunny\"}");
    edited.add_hatch("lookup", 5);
    edited.add_hatch("fresh hatch", 65535);
    edited.add_view("map-view", ("com.example.maps", "maps-package"), true, &["center", "zoom"], "agent");
    let valid = edited.validate().is_ok();
    let after = edited.encode();
    let tool = original.tools.get(0).unwrap();
    let module = original.modules.get(0).unwrap();
    let truncated = Plan::decode(&before[..before.len() - 1]).is_err();
    // A dangling action reference written through the rows: validate refuses.
    let mut broken = Plan::decode(&before).unwrap();
    let mut row = broken.tools.get(0).unwrap().clone();
    row.action = ActionsId(999);
    broken.tools[0] = row;
    let bad = tag(&broken.validate().unwrap_err());
    let checks = [
        ("tool name", original.str(tool.name)),
        ("tool description", original.str(tool.description)),
        ("module extension", original.str(module.extension)),
        ("module package", original.str(module.package)),
        ("module declared", original.str(module.declared)),
    ];
    let mut k = String::new();
    k.push_str("// Generated by shared/oracle/plan_fixture.rs from Rust's exact_plan.\n");
    k.push_str(
        "fn plan_fixture_is(text: PlanText, owned: Arena[u8], data, want: Slice[u8]) -> bool:\n\
         \tfacets no_gc, fuel\n\
         \tif text.len!=want.len: return false\n\
         \tfor i in 0..<want.len:\n\
         \t\tvar c: u8=0\n\
         \t\tif text.lent:\n\
         \t\t\tc=data[text.offset+i]\n\
         \t\telse:\n\
         \t\t\tc=owned.at(text.offset+i)\n\
         \t\tif c!=want[i]: return false\n\
         \treturn true\n\n\
         // a, past its first skip bytes, equals b.\n\
         fn plan_fixture_same(a: Arena[u8], skip: u32, b: Slice[u8]) -> bool:\n\
         \tfacets no_gc, fuel\n\
         \tif a.len<skip or a.len-skip!=b.len: return false\n\
         \tfor i in 0..<b.len:\n\
         \t\tif a.at(skip+i)!=b[i]: return false\n\
         \treturn true\n\n",
    );
    // Open and read.
    k.push_str(&format!("pub fn test_plan_shared_open() -> bool:\n\tfacets no_gc, fuel\n\tlet data={}\n", literal(&before)));
    k.push_str("\tvar view=PlanCodecView(header: PlanHeader(kernel_schema_digest: 0, compiler_identity: 0, app_id: PlanText(offset: 0, len: 0, lent: true), router: 0, locale: 0, format: 0, snapshot_entry: PlanText(offset: 0, len: 0, lent: true), surface: PlanText(offset: 0, len: 0, lent: true), snapshot_refresh: 0), code: PlanBytes(offset: 0, len: 0), bytes: PlanBytes(offset: 0, len: 0))\n");
    k.push_str("\tvar spans: Arena[PlanText]=arena_new(0)\n\tvar tables: Arena[PlanTable]=arena_new(0)\n\tvar cells: Arena[u64]=arena_new(0)\n\tvar scratch: FixedArray[u32,1024]=fixed_new()\n\tvar owned: Arena[u8]=arena_new(0)\n");
    k.push_str("\tlet e=plan_open(data:, mode: 0, entry: b\"\", edit view:, edit spans:, edit tables:, edit cells:, edit scratch: scratch.as_mut_slice())\n\tif e.tag!=0: return false\n");
    k.push_str(&format!(
        "\tif view.header.kernel_schema_digest!={} or view.header.compiler_identity!={}: return false\n",
        original.kernel_schema_digest, original.compiler_identity
    ));
    k.push_str("\tlet tools=plan_tools_of(tables)\n\tlet modules=plan_modules_of(tables)\n");
    k.push_str(&format!("\tif tools.rows!={} or modules.rows!={}: return false\n", original.tools.len(), original.modules.len()));
    k.push_str("\tlet tool=plan_tools_read(t: tools, cells:, data:, id: 0)\n\tlet module=plan_modules_read(t: modules, cells:, data:, id: 0)\n");
    for (i, (what, want)) in checks.iter().enumerate() {
        let field = ["tool.name", "tool.description", "module.extension", "module.package", "module.declared"][i];
        k.push_str(&format!(
            "\t// {what}\n\tif not plan_fixture_is(text: plan_str(spans:, id: {field}.index), owned:, data:, want: {}): return false\n",
            literal(want.as_bytes())
        ));
    }
    k.push_str(&format!(
        "\tif tool.additive!={} or tool.idempotent!={} or tool.closed!={}: return false\n",
        tool.additive, tool.idempotent, tool.closed
    ));
    k.push_str("\tif plan_str(spans:, id: spans.len).len!=0: return false\n");
    k.push_str("\tvar again: Arena[u8]=arena_new(0)\n\tlet code=data.tail(view.code.offset).take(view.code.len)\n\tlet bytes=data.tail(view.bytes.offset).take(view.bytes.len)\n");
    k.push_str("\tif not plan_save(header: view.header, tables:, cells:, spans:, owned:, data:, bytes:, code:, edit dst: again): return false\n");
    k.push_str("\tif not plan_fixture_same(a: again, skip: 0, b: data): return false\n");
    k.push_str("\treturn plan_admit(header: view.header, tables:, cells:, spans:, owned:, data:, bytes:, code:, edit scratch: scratch.as_mut_slice()).tag==0\n\n");
    // Edit and save.
    k.push_str(&format!("pub fn test_plan_shared_edits() -> bool:\n\tfacets no_gc, fuel\n\tlet data={}\n", literal(&before)));
    k.push_str("\tvar view=PlanCodecView(header: PlanHeader(kernel_schema_digest: 0, compiler_identity: 0, app_id: PlanText(offset: 0, len: 0, lent: true), router: 0, locale: 0, format: 0, snapshot_entry: PlanText(offset: 0, len: 0, lent: true), surface: PlanText(offset: 0, len: 0, lent: true), snapshot_refresh: 0), code: PlanBytes(offset: 0, len: 0), bytes: PlanBytes(offset: 0, len: 0))\n");
    k.push_str("\tvar spans: Arena[PlanText]=arena_new(0)\n\tvar tables: Arena[PlanTable]=arena_new(0)\n\tvar cells: Arena[u64]=arena_new(0)\n\tvar scratch: FixedArray[u32,1024]=fixed_new()\n\tvar owned: Arena[u8]=arena_new(0)\n\tvar joined: FixedArray[u8,64]=fixed_new()\n");
    k.push_str("\tif plan_open(data:, mode: 0, entry: b\"\", edit view:, edit spans:, edit tables:, edit cells:, edit scratch: scratch.as_mut_slice()).tag!=0: return false\n");
    k.push_str("\tvar pool=plan_pool(spans)\n");
    k.push_str("\tif not plan_edit_tool_face(edit tables:, edit cells:, edit pool:, edit spans:, edit owned:, data:, i: 0, json: b\"{\\\"intents\\\":[\\\"lookup\\\"]}\"): return false\n");
    k.push_str("\tif not plan_edit_module_substitute(edit tables:, edit cells:, edit pool:, edit spans:, edit owned:, data:, i: 0, json: b\"{\\\"weather\\\":\\\"sunny\\\"}\"): return false\n");
    k.push_str("\tif not plan_edit_add_hatch(edit tables:, edit cells:, edit pool:, edit spans:, edit owned:, data:, word: b\"lookup\", platforms: 5): return false\n");
    k.push_str("\tif not plan_edit_add_hatch(edit tables:, edit cells:, edit pool:, edit spans:, edit owned:, data:, word: b\"fresh hatch\", platforms: 65535): return false\n");
    k.push_str("\tvar ends: FixedArray[u32,2]=fixed_new()\n\tends[0]=6\n\tends[1]=10\n");
    k.push_str("\tif not plan_edit_add_view(edit tables:, edit cells:, edit pool:, edit spans:, edit owned:, data:, tag: b\"map-view\", extension: b\"com.example.maps\", package: b\"maps-package\", displayed: true, binds: b\"centerzoom\", ends: ends.as_slice(), agent: b\"agent\", edit scratch: joined.as_mut_slice()): return false\n");
    k.push_str("\tlet tool=plan_tools_read(t: plan_tools_of(tables), cells:, data:, id: 0)\n");
    k.push_str("\tif not plan_fixture_is(text: plan_str(spans:, id: tool.face.index), owned:, data:, want: b\"{\\\"intents\\\":[\\\"lookup\\\"]}\"): return false\n");
    k.push_str("\tlet hatch=plan_hatches_read(t: plan_hatches_of(tables), cells:, data:, id: 1)\n");
    k.push_str("\tif hatch.platforms!=65535 or not plan_fixture_is(text: plan_str(spans:, id: hatch.word.index), owned:, data:, want: b\"fresh hatch\"): return false\n");
    k.push_str("\tif plan_views_of(tables).rows!=1: return false\n");
    k.push_str("\tlet code=data.tail(view.code.offset).take(view.code.len)\n\tlet bytes=data.tail(view.bytes.offset).take(view.bytes.len)\n");
    k.push_str(&format!(
        "\tlet admitted=plan_admit(header: view.header, tables:, cells:, spans:, owned:, data:, bytes:, code:, edit scratch: scratch.as_mut_slice())\n\tif (admitted.tag==0)!={valid}: return false\n"
    ));
    k.push_str("\tvar saved: Arena[u8]=arena_new(0)\n\tif not saved.push(7): return false\n");
    k.push_str("\tif not plan_save(header: view.header, tables:, cells:, spans:, owned:, data:, bytes:, code:, edit dst: saved): return false\n");
    k.push_str("\tif saved.at(0)!=7: return false\n");
    k.push_str(&format!("\treturn plan_fixture_same(a: saved, skip: 1, b: {})\n\n", literal(&after)));
    // Refusal.
    k.push_str(&format!("pub fn test_plan_shared_refusal() -> bool:\n\tfacets no_gc, fuel\n\tlet data={}\n", literal(&before)));
    k.push_str("\tvar view=PlanCodecView(header: PlanHeader(kernel_schema_digest: 0, compiler_identity: 0, app_id: PlanText(offset: 0, len: 0, lent: true), router: 0, locale: 0, format: 0, snapshot_entry: PlanText(offset: 0, len: 0, lent: true), surface: PlanText(offset: 0, len: 0, lent: true), snapshot_refresh: 0), code: PlanBytes(offset: 0, len: 0), bytes: PlanBytes(offset: 0, len: 0))\n");
    k.push_str("\tvar spans: Arena[PlanText]=arena_new(0)\n\tvar tables: Arena[PlanTable]=arena_new(0)\n\tvar cells: Arena[u64]=arena_new(0)\n\tvar scratch: FixedArray[u32,1024]=fixed_new()\n");
    k.push_str("\tvar owned: Arena[u8]=arena_new(0)\n");
    k.push_str("\tif plan_open(data:, mode: 0, entry: b\"\", edit view:, edit spans:, edit tables:, edit cells:, edit scratch: scratch.as_mut_slice()).tag!=0: return false\n");
    k.push_str("\tvar pool=plan_pool(spans)\n");
    k.push_str("\t// Rust panics on a missing row and refuses a platforms value above u16.\n");
    k.push_str("\tif plan_edit_tool_face(edit tables:, edit cells:, edit pool:, edit spans:, edit owned:, data:, i: 1, json: b\"{}\"): return false\n");
    k.push_str("\tif plan_edit_module_substitute(edit tables:, edit cells:, edit pool:, edit spans:, edit owned:, data:, i: 1, json: b\"{}\"): return false\n");
    k.push_str("\tif plan_edit_add_hatch(edit tables:, edit cells:, edit pool:, edit spans:, edit owned:, data:, word: b\"x\", platforms: 65536): return false\n");
    k.push_str("\tif plan_hatches_of(tables).rows!=0: return false\n");
    k.push_str(&format!(
        "\tvar t=plan_tools_of(tables)\n\tvar row=plan_tools_read(t:, cells:, data:, id: 0)\n\trow.action=999\n\
         \tif not plan_tools_replace(edit t:, edit cells:, data:, id: 0, value: row, limit: PLAN_NONE): return false\n\
         \ttables[PLAN_TABLE_TOOLS]=t\n\
         \tlet code=data.tail(view.code.offset).take(view.code.len)\n\tlet bytes=data.tail(view.bytes.offset).take(view.bytes.len)\n\
         \tlet bad=plan_admit(header: view.header, tables:, cells:, spans:, owned:, data:, bytes:, code:, edit scratch: scratch.as_mut_slice())\n\
         \tif bad.tag!={bad} or bad.row!=0: return false\n"
    ));
    k.push_str(&format!(
        "\tvar view2=PlanCodecView(header: view.header, code: view.code, bytes: view.bytes)\n\tvar spans2: Arena[PlanText]=arena_new(0)\n\tvar tables2: Arena[PlanTable]=arena_new(0)\n\tvar cells2: Arena[u64]=arena_new(0)\n\tlet e=plan_open(data: data.take(data.len-1), mode: 0, entry: b\"\", edit view: view2, edit spans: spans2, edit tables: tables2, edit cells: cells2, edit scratch: scratch.as_mut_slice())\n\treturn (e.tag!=0)=={truncated}\n"
    ));
    print!("{k}");
}
