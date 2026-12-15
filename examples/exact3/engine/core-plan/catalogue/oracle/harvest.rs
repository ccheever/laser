#![allow(dead_code, unused_imports)]
extern crate alloc;
use exact_core_plan::{StyleColumn, PROPERTY_WORDS};
use exact_plan::{builder::PlanBuilder, generated::*, Plan, Value};
#[path = "src/catalog.rs"]
mod catalog;
use catalog::AdmissionHost;
#[path = "src/rows.rs"]
mod rows;
#[path = "src/support.rs"]
mod support;
#[path = "src/terminal.rs"]
mod terminal;
#[path = "src/vocab.rs"]
mod vocab;
use support::{Field, Lower};

// Only presence and dispatch are observable by the unmodified rows.rs.
struct Data {
    viewport: Option<()>,
    terminal_surface: Option<()>,
    host_facts: Option<()>,
    accounts: bool,
}
struct Links {
    data: Option<&'static Data>,
    opcodes: fn(&str) -> bool,
}
const NONE: u32 = u32::MAX;
fn field(f: Field) -> u32 {
    match f {
        Field::Text => 2,
        Field::Role => 3,
        Field::Heading => 4,
        Field::String(s) => 6 | ((s as u32) << 8),
        Field::Style(p, w) => 5 | ((p.0 as u32) << 8) | ((w as u32) << 24),
        Field::HostStyle(id) => (id as u32) << 8,
        Field::Column(id, k) => 7 | ((id as u32) << 8) | ((k as u32) << 24),
        Field::Border { ordinal, property } => {
            1 | ((ordinal as u32) << 8) | ((property as u32) << 24)
        }
    }
}
fn lower(r: Option<Lower>) -> u32 {
    use Lower::*;
    match r {
        None => NONE,
        Some(Metadata) => 0,
        Some(Literal) => 1,
        Some(ControlType) => 3,
        Some(PlaceholderColour) => 4,
        Some(Property(f)) => 2 | (field(f) << 8),
        Some(Paint(i)) => 5 | ((i as u32) << 8),
        Some(Node(k)) => 6 | ((k as u32) << 8),
        Some(Style(p)) => 7 | ((p.0 as u32) << 8),
        Some(Column(i, k)) => 8 | ((i as u32) << 8) | ((k as u32) << 24),
    }
}
fn words() {
    use catalog::*;
    use support::*;
    for (g, group) in [NODES, PROPS, STYLES].into_iter().enumerate() {
        for (i, &(id, _)) in group.iter().enumerate() {
            println!("row\t{}\t{g}\t{i}\t{id}", name(group, id).unwrap());
        }
        for id in (0..=332).chain([u16::MAX]) {
            let at = name(group, id).and_then(|n| group.iter().position(|v| v.1 == n));
            println!("name\t\t{g}\t{id}\t{}", at.map_or(NONE, |i| i as u32));
        }
    }
    for (i, &(k, v)) in ROLES.iter().enumerate() {
        println!("row\t{k}\t3\t{i}\t{v}")
    }
    for (i, &(id, b, w)) in STATES.iter().enumerate() {
        println!("row\t{w}\t4\t{i}\t{}", (b << 16) | id as u32)
    }
    for (g, rs) in [(6, SUPPORT), (7, LIST_SUPPORT)] {
        for (i, &(key, r)) in rs.iter().enumerate() {
            println!("selected\t{key}\t{g}\t{i}\t{}", lower(Some(r)));
        }
    }
    for (i, k) in MUTATION_WORK.iter().enumerate() {
        println!("row\t{k}\t8\t{i}\t0")
    }
    for (i, &(key, id, bit)) in UNREAD.iter().enumerate() {
        println!("row\t{key}\t9\t{i}\t{id}");
        for mask in [0, bit, !bit, u32::MAX] {
            println!(
                "unread\t{key}\t{id}\t{i}\t{bit}\t{mask}\t{}\t{}\t{}",
                unread_key::<{ u32::MAX }>(mask, key) as u32,
                unread_key::<512>(mask, key) as u32,
                unread_key::<0>(mask, key) as u32
            );
        }
    }
    for (i, &(id, f)) in GUARD_CALLS.iter().enumerate() {
        println!("row\t{f:?}\t10\t{i}\t{id}")
    }
    for (i, (key, _)) in section_counts(&Plan::default()).iter().enumerate() {
        println!("row\t{key}\t11\t{i}\t{i}")
    }
    for (i, key) in [
        VISIBILITY_KEY,
        ROOT_FONT_COMMAND,
        ROOT_FONT_KEY,
        PAGE_TABLES[0],
        CATALOGUE,
    ]
    .iter()
    .enumerate()
    {
        println!("row\t{key}\t15\t{i}\t0")
    }
    for (i, n) in [
        KERNEL_DIGEST,
        HEADING_LEVEL[0] as u64,
        HEADING_LEVEL[1] as u64,
        FLAGS[0] as u64,
        FLAGS[1] as u64,
        VALUED as u64,
        RANGE[0] as u64,
        RANGE[1] as u64,
        RANGE[2] as u64,
        VISIBILITY_ID as u64,
    ]
    .iter()
    .enumerate()
    {
        println!("constant\t\t{i}\t{}\t{}", *n as u32, n >> 32);
    }
    println!("masks\t\t{PLAIN_TEXT_NONE}\t{UNREAD_ROWS}");
    for id in (0..=333).chain([u16::MAX]) {
        println!(
            "id\t\t{id}\t{}\t{}\t{}\t{}\t{}\t{}",
            carried(id).map_or(NONE, |k| k as u32),
            native_reader_for(id, false),
            native_reader_for(id, true),
            unread_row(id).unwrap_or(0),
            unread_style::<PLAIN_TEXT_NONE>(id) as u32,
            unread_style::<UNREAD_ROWS>(id) as u32
        );
    }
    let mut keys = std::collections::BTreeSet::<String>::new();
    for (group, prefix) in [(NODES, "node."), (PROPS, "prop."), (STYLES, "style.")] {
        keys.extend(group.iter().map(|r| qualified(prefix, r.1)));
    }
    keys.extend(SUPPORT.iter().chain(LIST_SUPPORT).map(|r| r.0.to_owned()));
    for (group, prefix) in [
        (Stdlib::ALL.map(|x| x.name()).to_vec(), "stdlib."),
        (TypeKind::ALL.map(|x| x.name()).to_vec(), "types.kind."),
    ] {
        keys.extend(group.into_iter().map(|s| qualified(prefix, s)));
    }
    keys.extend(Opcode::ALL.map(|op| format!("opcode.{op:?}")));
    keys.extend(include_str!("tests/census.tsv").lines().filter_map(|line| {
        let mut cols = line.split('\t');
        matches!(cols.next()?, "used" | "missing").then(|| cols.next().unwrap().to_string())
    }));
    keys.extend(
        [
            "",
            "stdlib.",
            "types.kind.",
            "types.kind.not",
            "style.rotate",
            "style.rotate_axis",
            "slots.init",
            "command.openURL",
            "command.scrollBy",
            "layout.image-paint-order",
            "layout.positioned-paint-order",
            "value.prop.href",
            "node.unknown-255",
            "prop.unknown-65535",
            "prop.é",
        ]
        .map(String::from),
    );
    let mut rules = vec![];
    for key in keys {
        let r = lookup(&key);
        if let Some(q) = r {
            rules.push(q);
        }
        print!(
            "lookup\t{key}\t{}\t{}\t{}",
            lower(r),
            lower(terminal::style(&key)),
            lower(terminal::lookup(&key))
        );
        for host in [
            AdmissionHost::Portable,
            AdmissionHost::UIKit,
            AdmissionHost::AppKit,
            AdmissionHost::AndroidCanvas,
        ] {
            for u in [false, true] {
                print!("\t{}", lower(lookup_for(&key, u, host)));
            }
        }
        println!();
    }
    use exact_core::scene_delta::columns::Kind;
    for f in [
        Field::Border {
            ordinal: 65535,
            property: 255,
        },
        Field::HostStyle(65535),
        Field::Style(exact_core::style_ir::StylePropId(65535), true),
        Field::Column(65535, Kind::Float),
        Field::Text,
        Field::Role,
        Field::Heading,
    ] {
        println!(
            "property\t\t{}\t{}",
            field(f),
            field(Lower::Property(f).field(false).unwrap())
        );
    }
    rules.extend([Kind::Str, Kind::Bool, Kind::Int, Kind::Float].map(|k| Lower::Column(65535, k)));
    rules.sort_by_key(|r| lower(Some(*r)));
    rules.dedup_by_key(|r| lower(Some(*r)));
    for r in rules {
        println!(
            "lower\t\t{}\t{}\t{}\t{}\t{}",
            lower(Some(r)),
            r.style().map_or(NONE, |p| p.0 as u32),
            r.column() as u32,
            r.field(false).map_or(NONE, field),
            r.field(true).map_or(NONE, field)
        );
        if let Some(f) = r.field(false) {
            println!("named\t{}\t{}", named(f).unwrap_or(""), field(f));
        }
    }
}

fn numeric() {
    use StyleColumn::*;
    for c in [Web, Ios, Mac, Neutral, Material, Terminal] {
        println!(
            "inset\t\t{}\t{}",
            c as u32,
            exact_core_plan::vocab::list_row_inset(c).map_or(NONE, f32::to_bits)
        );
    }
    let mut bits = vec![
        0,
        1,
        0x000fffffffffffff,
        0x0010000000000000,
        0x7fefffffffffffff,
        0x7ff0000000000000,
        0x7ff8000000000034,
        0x7ff0000000000034,
    ];
    for v in [
        0.5_f64,
        1.,
        1.5,
        2.5,
        6.,
        4503599627370496.,
        9007199254740992.,
    ] {
        bits.extend([v.to_bits() - 1, v.to_bits(), v.to_bits() + 1]);
    }
    let mut seed = 0x789abc0123u64;
    for _ in 0..128 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        bits.push(seed);
    }
    let normalize = |x: f64| {
        if x.is_nan() {
            0x7ff8000000000000
        } else {
            x.to_bits()
        }
    };
    let mut differences = [(0u32, 0u64); 3];
    for b in bits {
        for raw in [b, b ^ (1 << 63)] {
            let x = f64::from_bits(raw);
            let r = normalize(libm::round(x));
            let c = normalize(libm::ceil(x));
            let z = x.is_finite() && libm::trunc(x) == x;
            let original = exact_core_plan::vocab::f64_fract_is_zero(x);
            for (i, d) in [
                (original != z) as u64,
                normalize(vocab::f64_round(x)).abs_diff(r),
                normalize(vocab::f64_ceil(x)).abs_diff(c),
            ]
            .into_iter()
            .enumerate()
            {
                if d != 0 {
                    differences[i].0 += 1;
                    differences[i].1 = differences[i].1.max(d);
                }
            }
            println!(
                "float\t\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                raw as u32,
                raw >> 32,
                z as u32,
                r as u32,
                r >> 32,
                c as u32,
                c >> 32
            );
        }
    }
    std::fs::write(
        "platform.txt",
        format!("fract, round, ceil (different, max bit distance) {differences:?}"),
    )
    .unwrap();
}

fn main() {
    use catalog::AdmissionHost::*;
    use StyleColumn::*;
    for host in [Portable, UIKit, AppKit, AndroidCanvas] {
        for column in [
            Some(Web),
            Some(Ios),
            Some(Mac),
            Some(Neutral),
            Some(Material),
            Some(Terminal),
            None,
        ] {
            println!(
                "viewport\t\t{}\t{}\t{}",
                host as u32,
                column.map_or(u32::MAX, |c| c as u32),
                host.uikit_viewport(column) as u32
            );
        }
    }
    words();
    numeric();
    link_cases();
    traces();
    feature_cases();
    table_cases();
}

fn link_cases() {
    let keys = [
        "opcode.",
        "opcode.ok",
        "opcode.no",
        "unknown",
        "style.",
        "value.style.color",
        "style-binding.a",
        "handlers.event.a",
        "node.x",
        "nodes.x",
        "prop.x",
        "value.prop.x",
        "regions.x",
        "timers.x",
        "completion.timers.a",
        "list.x",
        "resources.x",
        "table.x",
        "theme.x",
        "theme",
        "command.openWindow",
        "value.prop.semanticTag",
        "value.prop.semanticTag.dl",
        "value.prop.semanticTag.dd",
        "regions.style-binding.computed",
        "style.value-unlinked",
        "value.style.press_haptic",
        "resource.exactViewport",
        "completion.exactViewport",
        "resource.exactSurface",
        "completion.exactSurface",
        "resource.exactTime",
        "completion.exactTime",
        "resource.exactDelivery",
        "completion.exactDelivery",
        "resource.exactActivities",
        "completion.exactActivities",
        "resource.exactPage",
        "completion.exactPage",
        "send.startActivity",
        "completion.startActivity",
        "send.updateActivity",
        "completion.updateActivity",
        "send.endActivity",
        "completion.endActivity",
        "resource.exactAccount",
        "completion.exactAccount",
        "send.exactSignIn",
        "completion.exactSignIn",
        "send.exactSignOut",
        "completion.exactSignOut",
        "resource.exactSignOut",
        "send.exactTime",
        "mutations.then",
        "send.sources",
        "send.scheduled",
        "mutations.assigned",
    ];
    for flags in [0u32, 1, 3, 5, 9, 17, 30, 31, 32, 64, 192, 256, 511] {
        let data = Box::leak(Box::new(Data {
            viewport: (flags & 2 != 0).then_some(()),
            terminal_surface: (flags & 4 != 0).then_some(()),
            host_facts: (flags & 8 != 0).then_some(()),
            accounts: flags & 16 != 0,
        }));
        let links = Links {
            data: if flags & 30 == 0 { None } else { Some(data) },
            opcodes: |s| s == "ok",
        };
        for key in keys {
            let yes = |_: &str| (flags & 256 != 0).then_some(Lower::Metadata);
            let args = (flags & 32 != 0, flags & 64 != 0);
            let result = match (flags & 1 != 0, flags & 128 != 0) {
                (true, true) => links.supports::<true, 128>(key, &yes, args.0, args.1),
                (true, false) => links.supports::<true, 0>(key, &yes, args.0, args.1),
                (false, true) => links.supports::<false, 128>(key, &yes, args.0, args.1),
                (false, false) => links.supports::<false, 0>(key, &yes, args.0, args.1),
            };
            let (request, reply) = if let Some(s) = key.strip_prefix("opcode.") {
                (2, (links.opcodes)(s))
            } else {
                (1, yes(key).is_some())
            };
            println!(
                "links\t{key}\t{flags}\t{request}\t{}\t{}",
                reply as u32, result as u32
            );
        }
    }
}

fn traces() {
    use exact_core_data::terminal_surface::{Project, Sample};
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    static CALLS: AtomicU32 = AtomicU32::new(0);
    fn project(_: &Plan, t: TypesId, s: &Sample) -> Option<Value> {
        assert_eq!(s, &Sample::default());
        CALLS.fetch_add(1, Relaxed);
        (t.0 == 2).then_some(Value::Bool(true))
    }
    for args in [0, 1, 2, u32::MAX] {
        for each in [0, 1, u32::MAX] {
            for mode in 0..3 {
                let mut b = PlanBuilder::new(0, 0);
                b.resource("terminal", "exactSurface", &[], TypesId(mode), None);
                let mut r = b.plan().resources[0].clone();
                r.args.len = args;
                r.each.len = each;
                CALLS.store(0, Relaxed);
                let ok = terminal::surface_fields_ok(
                    b.plan(),
                    &r,
                    (mode != 0).then_some(project as Project),
                );
                println!(
                    "surface\t\t{args}\t{each}\t{mode}\t{}\t{}",
                    CALLS.load(Relaxed),
                    ok as u32
                );
            }
        }
    }
    let mut b = PlanBuilder::new(0, 0);
    let mut pool = String::new();
    let mut desc = vec![];
    for (name, package, tag) in [
        ("web", "", 0),
        ("same", "", 0),
        ("skip", "", 0),
        ("web", "local/", 1),
        ("same", "pkg", 2),
        ("same", "local", 1),
        ("skip", "local/app", 1),
        ("local", "local/x", 1),
        ("clock", "local/y", 2),
        ("exactTime", "pkg", 1),
    ] {
        let id = b.source(name, &[], TypesId(0));
        if tag == 0 {
            b.fetch(id, "GET", "", "", &[], &[], "", "", "")
        } else {
            b.module(id, ("", package), name, false, tag == 2, "", "", "")
        }
        desc.extend([
            pool.len(),
            name.len(),
            pool.len() + name.len(),
            package.len(),
            tag,
        ]);
        pool.push_str(name);
        pool.push_str(package);
    }
    println!(
        "source_rows\t{pool}\t{}",
        desc.iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join("\t")
    );
    let sources = rows::Sources::new(b.plan());
    for name in [
        "web",
        "same",
        "skip",
        "local",
        "clock",
        "abc",
        "",
        "exactAccount",
        "exactSignIn",
        "exactSignOut",
    ]
    .into_iter()
    .chain(exact_plan::RUNNER_OWNED_SOURCES.iter().copied())
    {
        let answer = sources.kind(name);
        let code = match answer {
            "fetches" => 8,
            "modules" => 9,
            "modules.live" => 10,
            "sources" => 11,
            _ => {
                assert_eq!(answer, name);
                0
            }
        };
        println!("source\t{name}\t{code}");
    }
}

// Exercise the plain and active fetches and timer gates of
// request_and_timer_features_follow_active_plan_fields plus GraphQL.
fn feature_cases() {
    for active in 0..=2 {
        let mut b = PlanBuilder::new(0, 0);
        let id = b.source("get", &[], TypesId(0));
        let method = if active == 0 { "GET" } else { "POST" };
        let body = ["", "json", "graphql"][active];
        b.fetch(
            id,
            method,
            "https://requests.example/read",
            "",
            if active == 2 { &["p"] } else { &[] },
            if active != 0 {
                &[("X-Client", "page")]
            } else {
                &[]
            },
            body,
            "",
            if active != 0 { "/value" } else { "" },
        );
        let p = b.plan();
        let f = &p.fetches[0];
        let mut keys = vec![];
        catalog::features(p, &mut |k, _| keys.push(k.to_owned()));
        println!(
            "fetch\t{method}{body}\t{}\t{}\t{}\t{}\t{}",
            method.len(),
            f.params.len,
            f.headers.len,
            p.str(f.pointer).len(),
            feature_mask(&keys)
        );
    }
    for wait in [0, 1, 9, 10, 99, 100, 255] {
        for gated in [false, true] {
            for keyed in [false, true] {
                let mut b = PlanBuilder::new(0, 0);
                let t = b.timer(1000, ActionsId(0), false);
                let code = exact_plan::Code { offset: 0, len: 3 };
                b.set_timer_gate(t, gated.then_some(code), keyed.then_some(code));
                let mut p = b.plan().clone();
                p.timers[0].wait = wait;
                let mut keys = vec![];
                let mut value = String::new();
                catalog::features(&p, &mut |k, v| {
                    keys.push(k.to_owned());
                    value.push_str(v)
                });
                let mask = feature_mask(&keys);
                println!(
                    "timer\t{value}\t{wait}\t{}\t{}\t{}\t{}",
                    gated as u32,
                    keyed as u32,
                    mask as u32,
                    mask >> 32
                );
            }
        }
    }
    for bits in 0..128 {
        let s = |i| if bits & (1 << i) != 0 { "x" } else { "" };
        let mut p = Plan::default();
        p.app_id = s(0).into();
        p.router = (bits & 2 != 0).then_some(SlotsId(0));
        p.locale = (bits & 4 != 0).then_some(SlotsId(0));
        p.format = (bits & 8 != 0).then_some(SlotsId(0));
        p.snapshot_entry = s(4).into();
        p.surface = s(5).into();
        p.snapshot_refresh = (bits & 64 != 0).then_some(SourcesId(0));
        let mut names = vec![];
        catalog::header(&p, &mut |key| names.push(key.to_string()));
        println!("header\t{}\t{bits}", names.join("|"));
        if bits < 32 {
            let mut b = PlanBuilder::new(0, 0);
            b.module(
                SourcesId(0),
                ("", "@fixture/meters"),
                "readClock",
                bits & 1 != 0,
                bits & 2 != 0,
                s(2),
                s(3),
                s(4),
            );
            let mut keys = vec![];
            catalog::module_features(b.plan(), &b.plan().modules[0], &mut |key, _| {
                keys.push(key.to_string())
            });
            println!("module\t{}\t{bits}", keys.join("|"));
        }
    }
}
fn feature_mask(names: &[String]) -> u64 {
    let keys = [
        "fetches.method",
        "fetches.params",
        "fetches.headers",
        "fetches.body",
        "fetches.document",
        "fetches.pointer",
        "timers.change",
        "timers.wait.",
        "timers.max_ms",
        "timers.tolerance_ms",
        "timers.interval_ms",
        "timers.once",
        "timers.frame",
        "timers.gated",
        "timers.gate",
        "timers.keyed",
        "timers.key",
    ];
    names.iter().fold(0, |mask, k| {
        mask | (1 << (19 + keys.iter().position(|v| v == k).unwrap()))
    })
}

fn table_cases() {
    use exact_plan::{Bytes, Code, StrId};
    for (table, width) in [
        (0, 1),
        (6, 4),
        (8, 11),
        (9, 3),
        (22, 9),
        (23, 9),
        (24, 1),
        (27, 1),
        (32, 1),
        (33, 9),
        (49, 1),
    ] {
        for active in 0..=width {
            let mut fields = vec![0u32; width];
            if active < width {
                fields[active] = 1;
            }
            let mut b = PlanBuilder::new(0, 0);
            let name = b.str("");
            let pages = b.str(if table == 33 && fields[6] != 0 {
                "x"
            } else {
                ""
            });
            let mut p = b.plan().clone();
            let ty = TypesId(0);
            let code = |len| Code { offset: 0, len };
            let bytes = |len| Bytes { offset: 0, len };
            let arg = |len| ArgsRange { start: 0, len };
            let f = &fields;
            match table {
                0 => p.types.push(TypesRow {
                    kind: TypeKind::ALL[f[0] as usize],
                    elem: None,
                    fields: Default::default(),
                    name,
                }),
                6 => p.slots.push(SlotsRow {
                    name,
                    ty,
                    init: code(f[0]),
                    owner: (f[1] != 0).then_some(ArmsId(0)),
                    late: f[2] != 0,
                    persist: f[3] != 0,
                }),
                8 => p.resources.push(ResourcesRow {
                    name,
                    source: name,
                    args: arg(f[0]),
                    context: f[1] as u16,
                    ty,
                    initial: bytes(f[2]),
                    initial_args: bytes(f[3]),
                    reader: f[4] != 0,
                    placeholder: (f[5] != 0).then_some(ResourcesId(0)),
                    placeholder_value: bytes(f[6]),
                    each: arg(f[7]),
                    transient: f[8] != 0,
                    keep: f[9] != 0,
                    gate: arg(f[10]),
                }),
                9 => p.mutations.push(MutationsRow {
                    name,
                    slot: SlotsId(0),
                    ty,
                    refreshes: MutationRefreshesRange {
                        start: 0,
                        len: f[0],
                    },
                    then: (f[1] != 0).then_some(ActionsId(0)),
                    mode: MutationMode::ALL[f[2] as usize],
                }),
                22 => p.timers.push(TimersRow {
                    name,
                    change: f[0] != 0,
                    wait: f[1] as u8,
                    max_ms: f[2],
                    tolerance_ms: f[3],
                    interval_ms: f[4],
                    action: ActionsId(0),
                    once: f[5] != 0,
                    frame: f[6] != 0,
                    gated: f[7] != 0,
                    gate: code(0),
                    keyed: f[8] != 0,
                    key: code(0),
                }),
                23 => p.sequences.push(SequencesRow {
                    name,
                    gated: f[0] != 0,
                    gate: code(0),
                    keyed: f[1] != 0,
                    key: code(0),
                    tracks: code(f[2]),
                    bpm: code(f[3]),
                    from: code(f[4]),
                    count_in: code(f[5]),
                    clock: code(f[6]),
                    clock_out: code(f[7]),
                    ended: (f[8] != 0).then_some(ActionsId(0)),
                }),
                24 => p.regions.push(RegionsRow {
                    kind: RegionKind::ALL[f[0] as usize],
                    parent: None,
                    arm: None,
                    order: 0,
                    subject: code(0),
                    key: code(0),
                    arms: Default::default(),
                }),
                27 => p.surfaces.push(SurfacesRow {
                    mode: SurfaceArgsMode::ALL[f[0] as usize],
                    name,
                    args: Default::default(),
                }),
                32 => p.handlers.push(HandlersRow {
                    event: EventKind::ALL[f[0] as usize],
                    action: ActionsId(0),
                    args: arg(0),
                }),
                33 => p.routes.push(RoutesRow {
                    name,
                    pattern: name,
                    parent: (f[0] != 0).then_some(RoutesId(0)),
                    tab: f[1] != 0,
                    notfound: f[2] != 0,
                    render: RenderPolicy::ALL[f[3] as usize],
                    activate: ActivatePolicy::ALL[f[4] as usize],
                    paint: PaintPolicy::ALL[f[5] as usize],
                    pages,
                    pages_args: bytes(f[7]),
                    presentation: RoutePresentation::ALL[f[8] as usize],
                    detents: name,
                }),
                49 => p.route_params.push(RouteParamsRow {
                    route: RoutesId(0),
                    name,
                    is_query: false,
                    kind: RouteParamKind::ALL[f[0] as usize],
                    identity: false,
                    required: false,
                    default_value: name,
                    enum_values: name,
                }),
                _ => unreachable!(),
            }
            let mut visits = vec![];
            catalog::features(&p, &mut |prefix, _| visits.push(prefix.to_string()));
            let counts = catalog::section_counts(&p);
            println!(
                "feature\t{}\t{table}\t{}\t{}",
                visits.join("|"),
                counts[table].1,
                fields
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join("\t")
            );
        }
    }
}
