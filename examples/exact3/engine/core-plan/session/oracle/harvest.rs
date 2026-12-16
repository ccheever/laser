extern crate alloc;
use exact_core_plan::{Counts, IntoPlan, LaunchRoute, Links, PlanRef, require_supported};
mod boot_reference;
use exact_core_plan::RunLink;
mod run_reference;
mod timer_reference;
mod style_reference;
mod mounted_reference;
mod clock_reference;
mod write_reference;
mod state_reference;
use exact_core_plan::{STATEFUL, ROOT_FONT};
use exact_core::SlotId;
use exact_core_plan::{ActionError, Session, StyleColumn};
use exact_plan::Plan;

fn words(v: &[u64]) -> String {
    if v.is_empty() {
        return "-".to_owned();
    }
    v.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
}
fn record(
    trace: &str,
    op: u32,
    key: &str,
    payload: &[u64],
    input: &[u64],
    status: u32,
    output: &[u64],
) {
    record_bytes(trace, op, key.as_bytes(), payload, input, status, output)
}
fn record_bytes(
    trace: &str,
    op: u32,
    key: &[u8],
    payload: &[u64],
    input: &[u64],
    status: u32,
    output: &[u64],
) {
    let raw = key
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    println!(
        "{trace}\t{op}\t{raw}\t{}\t{}\t{status}\t{}",
        words(payload),
        words(input),
        words(output)
    );
}
fn launch(trace: &str, plan: &Plan, start: f64, column: bool) -> Option<Session> {
    launch_at(trace, plan, start, column, "/")
}
fn launch_at(trace: &str, plan: &Plan, start: f64, column: bool, path: &str) -> Option<Session> {
    let links = if column {
        exact_core_link::dynamic(StyleColumn::Web)
    } else {
        exact_core_link::DYNAMIC
    };
    let usage = exact_core_link::admit(plan).unwrap().used;
    let needs = exact_core_plan::needs_session(plan, &usage, links.opcodes);
    let inputs = [
        start.to_bits(),
        column as u64,
        needs as u64,
        u32::MAX as u64,
    ];
    match exact_core_plan::boot_selected(plan, 1, Default::default(), path, start, links) {
        Ok(s) => {
            record(
                trace,
                0,
                "",
                &[],
                &inputs,
                0,
                &[s.now().to_bits(), s.open_modals().is_some() as u64],
            );
            Some(s)
        }
        Err(msg) => {
            let code = match msg.as_str() {
                "launch clock must fit the exact nonnegative millisecond range" => 1,
                "supply the host metric column before boot" => 2,
                _ => panic!("{msg}"),
            };
            record(trace, 0, "", &[], &inputs, code, &[]);
            None
        }
    }
}
fn advance(trace: &str, s: &mut Session, delta: f64) {
    let code = match s.advance(delta) {
        Ok(()) => 0,
        Err(ActionError::NonFiniteClock) => 3,
        Err(ActionError::ClockOutOfRange) => 4,
        Err(other) => panic!("{other:?}"),
    };
    record(
        trace,
        2,
        "",
        &[],
        &[delta.to_bits()],
        code,
        &[s.now().to_bits()],
    );
    record(trace, 1, "", &[], &[], 0, &[s.now().to_bits()]);
}
fn anchors(trace: &str, s: &mut Session) {
    for (op, slot, generation, child) in [
        (4, 9, 0, 0),
        (3, 9, 0, 5),
        (3, 9, 1, 8),
        (3, 2, 1, 0),
        (4, 9, 0, 0),
        (4, 9, 1, 0),
        (3, 9, 0, 12),
        (5, 9, 0, 0),
        (5, 9, 0, 0),
        (4, 2, 1, 0),
        (4, 9, 1, 0),
        (5, 9, 1, 0),
        (3, u32::MAX, u32::MAX, u32::MAX),
        (4, u32::MAX, u32::MAX, 0),
    ] {
        let id = SlotId { slot, generation };
        let answer = match op {
            3 => vec![s.anchor_sub_arena(id, child) as u64],
            _ => {
                let v = if op == 4 {
                    s.anchored_sub_arena(id)
                } else {
                    s.unanchor_sub_arena(id)
                };
                v.map_or_else(|| vec![0], |v| vec![1, v as u64])
            }
        };
        record(
            trace,
            op,
            "",
            &[],
            &[(generation as u64) << 32 | slot as u64, child as u64],
            0,
            &answer,
        );
    }
}
include!("queues.rs");
include!("turns.rs");
include!("live.rs");
include!("site.rs");
include!("canonical.rs");
include!("components.rs");
include!("visits.rs");
include!("order.rs");
include!("pages.rs");
include!("parameters.rs");
include!("gates.rs");
include!("intents.rs");
include!("reads.rs");
include!("settings.rs");
include!("viewport.rs");
include!("mount.rs");
include!("boot_order.rs");
include!("parent.rs");
include!("marked.rs");
include!("forward_cases.rs");
include!("changes.rs");
include!("urls.rs");
include!("answers.rs");
include!("door.rs");
include!("data_reads.rs");
include!("curry.rs");
include!("guard_sets.rs");
include!("derive_table.rs");
include!("bindings.rs");
include!("effects.rs");
include!("agenda.rs");
include!("region_work.rs");
include!("values.rs");
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--curry-check") { return forward_cases(); }
    if std::env::args().nth(1).as_deref() == Some("--scope-check") { return scope_turns(); }
    if std::env::args().nth(1).as_deref() == Some("--mixed-check") { return mixed_turns(); }
    if std::env::args().nth(1).as_deref() == Some("--hook-check") { return marked_turns(); }
    if std::env::args().nth(1).as_deref() == Some("--clock-check") { return context_turns(); }
    if std::env::args().nth(1).as_deref() == Some("--style-check") { return style_reference::live(); }
    if std::env::args().nth(1).as_deref() == Some("--boot-check") { return boot_reference::live(); }
    if cfg!(cp_appkit) { return delivered_args(); }
    scalar_turns();
    write_sites();
    committed_effects();
    direct_turns();
    pending_prefix_turn();
    pending_values_turn();
    marked_turns();
    forward_cases();
    changed_slots();
    window_commands();
    reply_order::cases();
    reply_door::cases();
    data_reads::cases();
    curry::cases();
    effect_cases::cases();
    finish_cases::cases();
    named_root_turns();
    timer_views();
    inherited_timers();
    live_completions();
    context_turns();
    site_views();
    delivered_args();
    arithmetic_turns();
    division_turns();
    sample_turns();
    let empty = contract::compile(include_str!(concat!(
        env!("RUST_TREE"),
        "/apps/hello/app.contract"
    )))
    .unwrap();
    let stateful = contract::compile(include_str!(concat!(
        env!("CP_FIXTURES"),
        "/state.contract"
    )))
    .unwrap();
    guard_sets::cases(&stateful);
    derive_table::cases(&stateful);
    bindings::cases();
    canonical_cases(&empty, &stateful);
    journal_turns(&stateful);
    callback_drains(&stateful);
    command_batches();
    command_payloads();
    modal_batches();
    geometry_turns();
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() { eprintln!("resource_views start"); }
    resource_views();
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() { eprintln!("resource_views end"); }
    resource_refresh_views();
    structural_cases();
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() { eprintln!("resource_page_views start"); }
    resource_page_views();
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() { eprintln!("resource_page_views end"); }
    component_cases();
    component_failures();
    visible_reads();
    component_arguments();
    visible_subject();
    design_walks();
    canvas_walks();
    canvas_constants();
    canvas_booleans();
    window_pages();
    terminal_refreshes();
    parameter_cases();
    candidate_turns();
    fold_cases();
    spend_cases();
    gate_cases();
    callback_cases();
    source_cases();
    run_reference::cases(&stateful);
    run_reference::sends();
    run_reference::boundaries();
    timer_reference::cases(&stateful);
    timer_reference::faults();
    style_reference::cases();
    clock_reference::cases();
    write_reference::cases();
    write_reference::action_outputs();
    state_reference::cases();
    mounted_reference::cases(&stateful);
    setting_candidates();
    boot_reference::cases(&stateful);
    viewport_cases();
    mount_cases();
    boot_partitions();
    parent_cases();
    scalar_intents();
    agenda_cases(&stateful);
    region_work::cases();
    value_actions();
    modal_bounds("bounds_empty", &empty);
    for (name, plan) in [("empty", &empty), ("stateful", &stateful)] {
        let mut s = launch(name, plan, exact_core_plan::MAX_CLOCK - 1., true).unwrap();
        for n in include!("deltas.rs") {
            advance(name, &mut s, n);
        }
        for n in [-1., -0., f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.125] {
            advance(name, &mut s, n);
        }
        anchors(name, &mut s);
        effects(name, &mut s);
    }
    for (i, start) in [
        -1.,
        f64::NAN,
        f64::NEG_INFINITY,
        f64::INFINITY,
        exact_core_plan::MAX_CLOCK + 1.,
        -0.,
        0.,
        exact_core_plan::MAX_CLOCK,
    ]
    .into_iter()
    .enumerate()
    {
        for column in [false, true] {
            launch(&format!("boot{i}_{}", column as u8), &empty, start, column);
        }
    }
    let mut s = launch("random", &stateful, 1.25, true).unwrap();
    let mut seed = 0x7ab5_6bd9_104a_u64;
    for _ in 0..50 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let d = ((seed >> 38) as i32 - (1 << 25)) as f64 / 256.;
        advance("random", &mut s, d);
    }
}

fn sample_turns() {
    let plan = contract::compile(include_str!(concat!(
        env!("CP_FIXTURES"),
        "/route.contract"
    )))
    .unwrap();
    let trace = "sample";
    modal_bounds("bounds", &plan);
    let mut s = launch(trace, &plan, 10., true).unwrap();
    let current = s.route().unwrap().1.clone();
    for (now, good) in [
        (Some(11.), true),
        (Some(12.), false),
        (Some(10.), true),
        (None, true),
        (Some(f64::NAN), true),
        (Some(exact_core_plan::MAX_CLOCK + 1.), true),
        (Some(exact_core_plan::MAX_CLOCK), true),
    ] {
        let value = if good { current.clone() } else { Value::Unit };
        let ok = s.set_route(value, now).is_ok();
        assert_eq!(ok, good);
        record(
            trace,
            16,
            "",
            &[],
            &[now.is_some() as u64, now.unwrap_or_default().to_bits()],
            0,
            &[],
        );
        record(trace, 17, "", &[], &[0, ok as u64], 0, &[s.now().to_bits()]);
        record(trace, 1, "", &[], &[], 0, &[s.now().to_bits()]);
    }
}
