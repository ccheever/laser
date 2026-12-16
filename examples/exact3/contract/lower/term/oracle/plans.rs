use contract_lower::{
    Bound, Input, Site,
    termination::{Check, plan_warnings, plan_warnings_mapped},
};
use exact_plan::Plan;
mod projection {
    include!(concat!(env!("ORACLE"), "/adapter/plan.rs"));
}
include!(concat!(env!("K_WORK"), "/fixtures.rs"));

fn compile(src: &str) -> Plan {
    let file = contract_syntax::parse(src).unwrap();
    let checked = contract_types::check(&file, contract_lower::tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    contract_lower::lower(&checked, &analysis, None).unwrap()
}

fn input(x: Input) -> u64 {
    use Input::*;
    let (kind, id): (u64, u32) = match x {
        Reply(i) => (0, i.0),
        Mutation(i) => (1, i.0),
        Slot(i) => (2, i.0),
        Snapshot(i) => (3, i.0),
        PersistedState(i) => (4, i.0),
        CarriedState(i) => (5, i.0),
        LateState(i) => (6, i.0),
        Locale(i) => (7, i.0),
        Parameter(i, k) => return (8 << 48) | ((k as u64) << 32) | i.0 as u64,
        Route => (9, 0),
        RouteStack => (10, 0),
        RouteParameter(i) => (11, i.map_or(u32::MAX, |x| x.0)),
        Query(i) => (12, i.map_or(u32::MAX, |x| x.0)),
        Clock => (13, 0),
        Geometry => (14, 0),
        SharedFiles => (15, 0),
        Row(i) => (16, i.map_or(u32::MAX, |x| x.0)),
        AnalysisSnapshotLimit => (17, 0),
        AnalysisCallbackLimit => (18, 0),
        AnalysisIncomplete => (19, 0),
        PlanValue => (20, 0),
    };
    kind << 48 | id as u64
}
fn words(b: &Bound, d: &mut Vec<u64>) {
    match b {
        Bound::AtMost(n) => d.extend([0, *n]),
        Bound::FromInput(x) => d.extend([1, input(*x)]),
        Bound::FromInputs(xs) => {
            let v = xs.values();
            d.extend([2, v.len() as u64]);
            d.extend(v.into_iter().map(input))
        }
    }
}
fn site(s: Site) -> [u32; 3] {
    use Site::*;
    match s {
        Action(i) => [0, i.0, 0],
        Derive(i) => [1, i.0, 0],
        State(i) => [2, i.0, 0],
        Handler(n, h) => [3, n.0, h.0],
        Timer(i) => [4, i.0, 0],
        Sequence(i) => [5, i.0, 0],
        Resource(i) => [6, i.0, 0],
        RenderRegion(i) => [7, i.0, 0],
        RenderNode(i) => [8, i.0, 0],
    }
}
fn hex(b: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    for byte in b {
        write!(&mut s, "{byte:02x}").unwrap()
    }
    s
}

fn encode(list: &[contract_lower::LowerError], w: &mut Vec<u8>) {
    w.extend((projection::width(list.len())).to_le_bytes());
    for err in list {
        for n in [
            err.span.line,
            err.span.col,
            err.span.end_col,
            err.span.source_id,
            projection::width(err.id.len()),
            projection::width(err.message.len()),
        ] {
            w.extend(n.to_le_bytes());
        }
        w.extend(err.id.as_bytes());
        w.extend(err.message.as_bytes());
    }
}
// Lower with the compile path's diagnostics and keep its termination
// warnings, which the compiler maps through the checked root.
fn lower_warned(
    checked: &contract_types::Checked,
    a: &contract_analyze::Analysis,
    capture: bool,
) -> Result<(Plan, Option<contract_lower::Sites>, Vec<contract_lower::LowerError>), Vec<contract_lower::LowerError>> {
    let mut warned = Vec::new();
    let (plan, sites) = contract_lower::lower_all(
        checked,
        a,
        None,
        capture,
        contract_lower::Profile::Web,
        Some(&mut warned),
    )?;
    warned.retain(|w| w.id == "lower-termination-bound" || w.id == "unbounded-render-rows");
    Ok((plan, sites, warned))
}
fn record(
    name: &str,
    plan: &Plan,
    mapped: Option<(&contract_lower::Sites, &contract_types::Checked)>,
    render: bool,
) {
    record_compiled(name, plan, mapped, render, None)
}
fn record_compiled(
    name: &str,
    plan: &Plan,
    mapped: Option<(&contract_lower::Sites, &contract_types::Checked)>,
    render: bool,
    compiled: Option<(&contract_types::Checked, &[contract_lower::LowerError])>,
) {
    let sites = mapped.map(|m| m.0);
    let (p, text) = projection::project(plan);
    let c = Check::with_render_bindings(plan, render);
    let mut d = vec![
        c.iteration_sites() as u64,
        c.has_warnings() as u64,
        c.bounds().len() as u64,
    ];
    for (_, v, e) in c.coverage().rows() {
        d.extend([v as u64, e as u64]);
    }
    for b in c.bounds() {
        d.extend(site(b.site).map(u64::from));
        words(&b.steps, &mut d);
        words(&b.instances, &mut d);
    }
    let mut w = vec![];
    let plain = if let Some(s) = sites {
        plan_warnings_mapped(plan, s)
    } else {
        plan_warnings(plan)
    };
    let mut warnings = vec![];
    if let Some(s) = sites {
        c.warnings(s, |_, err| warnings.push(err))
    } else {
        warnings = plain.clone()
    }
    for list in [&plain, &warnings] {
        encode(list, &mut w);
    }
    let spans = projection::oracle_spans(mapped);
    // A compiled contract adds the checked spans and the compile path's
    // termination warnings.
    let extra = match compiled {
        Some((c, list)) => {
            let mut w = vec![];
            encode(list, &mut w);
            let spans = projection::oracle_checked_spans(sites, c);
            format!(
                " {} {}",
                hex(&spans.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>()),
                hex(&w)
            )
        }
        None => String::new(),
    };
    println!(
        "{name} {} {} {} {} {} {} {}{extra}",
        if render { 1 } else { 2 },
        hex(&p.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>()),
        hex(&text),
        hex(&plan.code),
        hex(&d.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>()),
        hex(&spans
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>()),
        hex(&w)
    );
}
fn mapped(name: &str, src: &str) {
    let f = contract_syntax::parse(src).unwrap();
    let checked = contract_types::check(&f, contract_lower::tags::style).unwrap();
    let a = contract_analyze::check(&checked).unwrap();
    let (plan, sites, warned) = lower_warned(&checked, &a, true).unwrap();
    record_compiled(name, &plan, sites.as_ref().map(|s| (s, &checked)), true, Some((&checked, &warned)));
    // Without a source map the compiler maps through the checked root
    // alone and reports every finding.
    let (plan, sites, warned) = lower_warned(&checked, &a, false).unwrap();
    assert!(sites.is_none());
    record_compiled(&format!("{name}_unmapped"), &plan, None, true, Some((&checked, &warned)));
}
// Every contract source in the tree that lowers on its own, with its
// source map: the applications first, then the corpora and test fixtures.
// Contracts that need imports or fail to check are skipped on both sides.
fn contracts(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().unwrap().to_str().unwrap();
        if path.is_dir() {
            if !name.starts_with('.') && name != "target" && name != "node_modules" {
                contracts(&path, out);
            }
        } else if name.ends_with(".contract") {
            out.push(path);
        }
    }
}
fn lowered(prefix: &str, root: &str, path: &std::path::Path) {
    let src = std::fs::read_to_string(path).unwrap();
    let rel = path.strip_prefix(root).unwrap().to_str().unwrap();
    let name: String = rel
        .trim_end_matches(".contract")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let Ok(f) = contract_syntax::parse(&src) else { return };
    let Ok(checked) = contract_types::check(&f, contract_lower::tags::style) else { return };
    let Ok(a) = contract_analyze::check(&checked) else { return };
    let Ok((plan, sites, warned)) = lower_warned(&checked, &a, true) else {
        return;
    };
    record_compiled(
        &format!("{prefix}{name}"),
        &plan,
        sites.as_ref().map(|s| (s, &checked)),
        true,
        Some((&checked, &warned)),
    );
}
fn apps() {
    let mut paths: Vec<_> = std::fs::read_dir("apps")
        .unwrap()
        .filter_map(|e| Some(e.ok()?.path().join("app.contract")))
        .filter(|p| p.is_file())
        .collect();
    paths.sort();
    for path in paths {
        lowered("app_", "apps", &path);
    }
}
fn corpus() {
    let mut paths = Vec::new();
    contracts(std::path::Path::new("."), &mut paths);
    for path in paths {
        if path.starts_with("./apps") {
            continue;
        }
        lowered("src_", ".", &path);
    }
}
fn branch(n: usize) -> Plan {
    use exact_plan::{Opcode, Stdlib, asm::Asm, builder::PlanBuilder};
    let mut builder = PlanBuilder::new(0, 1);
    let mut a = Asm::new();
    let other = a.label();
    let end = a.label();
    for _ in 0..n {
        a.number(0.0);
    }
    a.bool(true)
        .jump_if_false(other)
        .number(4.0)
        .jump(end)
        .place(other)
        .number(10.0)
        .place(end);
    a.call(Stdlib::Range).simple(Opcode::Pop);
    for _ in 0..n {
        a.simple(Opcode::Pop);
    }
    let body = builder.code(a);
    builder.action("branch", &[], &[], body);
    builder.finish().unwrap()
}
fn random_ranges(seed: u64) -> Plan {
    use exact_plan::{Opcode, Stdlib, asm::Asm, builder::PlanBuilder};
    let mut builder = PlanBuilder::new(0, 1);
    let mut state = seed;
    for (i, x) in [-1.0, 0.0, 1.5, 65535.0, 65536.0, 65537.0, 1e25]
        .into_iter()
        .chain((0..4).map(|_| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            (state >> 47) as f64
        }))
        .enumerate()
    {
        let mut a = Asm::new();
        a.number(x).call(Stdlib::Range).simple(Opcode::Pop);
        let body = builder.code(a);
        builder.action(&format!("compute{i}"), &[], &[], body);
    }
    builder.finish().unwrap()
}
fn strings() -> Plan {
    use exact_plan::{Opcode, Stdlib, asm::Asm, builder::PlanBuilder};
    let mut builder = PlanBuilder::new(0, 1);
    for (i, sep) in ["", "a", "much longer than input"].iter().enumerate() {
        let mut a = Asm::new();
        a.str(builder.str("aé🌵"))
            .str(builder.str(sep))
            .call(Stdlib::Split)
            .str(builder.str(","))
            .call(Stdlib::Join)
            .simple(Opcode::Pop);
        let body = builder.code(a);
        builder.action(&format!("split{i}"), &[], &[], body);
    }
    builder.finish().unwrap()
}
fn repeated_target() -> Plan {
    use exact_plan::{Opcode, Stdlib, asm::Asm, builder::PlanBuilder};
    let mut builder = PlanBuilder::new(0, 1);
    let mut a = Asm::new();
    let end = a.label();
    a.bool(true)
        .jump_if_false(end)
        .bool(false)
        .jump_if_false(end)
        .place(end);
    a.str(builder.str("AB"))
        .call(Stdlib::ToLowerCase)
        .str(builder.str(""))
        .call(Stdlib::Split)
        .simple(Opcode::Pop);
    let body = builder.code(a);
    builder.action("nested", &[], &[], body);
    builder.finish().unwrap()
}
mod cases;
mod generated;
mod vectors;
mod contracts;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("--generated") => return generated::run(),
        Some("--sample") => return generated::sample(args[2].parse().unwrap()),
        _ => {}
    }
    let limit = u32::MAX as usize;
    assert_eq!(projection::checked_width(limit), Some(u32::MAX));
    assert_eq!(projection::checked_width(limit + 1), None);
    assert_eq!(projection::checked_width(usize::MAX), None);
    if std::env::args().nth(1).as_deref() == Some("--limits") {
        return vectors::limits();
    }
    cases::cases(|name, plan| record(name, &plan, None, true));
    record("target", &repeated_target(), None, true);
    record("strings", &strings(), None, true);
    for (i, path) in [
        "contract/cli/tests/fixtures/termination/literal-over-bound.contract",
        "diag/fixtures/lower-termination-bound/input/app.contract",
        "diag/fixtures/lower-termination-bound/within/app.contract",
    ]
    .iter()
    .enumerate()
    {
        let src = std::fs::read_to_string(path).unwrap();
        record(&format!("fixture{i}"), &compile(&src), None, true);
        mapped(&format!("mapped{i}"), &src);
    }
    for (i, s) in remedies().iter().enumerate() {
        mapped(&format!("remedy{i}"), s);
    }
    record("loops", &loops(), None, true);
    for n in [1, 3, 24, 192] {
        record(&format!("scope{n}"), &scope(n), None, true);
    }
    record("skipped", &scope(3), None, false);
    for n in [2, 16, 128, 1024] {
        record(&format!("names{n}"), &formatting(n), None, true);
    }
    for n in [0, 255, 256, 257] {
        record(&format!("branch{n}"), &branch(n), None, true);
    }
    record("random", &random_ranges(1254), None, true);
    for n in [1, 63, 64, 65] {
        record(&format!("depth{n}"), &callback(n), None, true);
    }
    for (n, uses) in [(8, 1), (384, 1), (5632, 1), (2048, 1), (512, 128)] {
        record(&format!("work{n}"), &work_size(n, uses).0, None, true);
    }
    for (name, src) in contracts::CONTRACTS {
        mapped(name, src);
    }
    apps();
    corpus();
    // Generated plans past the committed 20,000 that refuse a mutant:
    // 21839 Text form of a library read (calls.lsrk f==18), 31895 the
    // Unknown result forms of four calls, 91396 Add of two nonnegative
    // numbers.
    generated::picks(&[21839, 31895, 91396]);
}
