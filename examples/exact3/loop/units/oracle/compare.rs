// Appended in a scratch copy below the private Rust API. Decisions stay
// in the original functions in the reference half of each comparison.
pub fn lo_compare(bench: bool) {
    use std::{hint::black_box, time::Instant};
    let mut state = 0x7d27be57187c00abu64;
    let mut draw = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state ^ (state >> 29)
    };
    let mut u = Unit::default();
    if std::env::args().nth(1).as_deref() == Some("pricebench") {
        return budget::lo_price_bench();
    }
    if std::env::args().nth(1).as_deref() == Some("reportbench") {
        return budget::lo_report_bench();
    }
    if bench {
        let jobs: Vec<_> = (0..128)
            .map(|i| {
                let x = Unit {
                    measured_ms: (i % 2 == 0).then_some(i * 10),
                    budget_ms: Some(550 + i),
                    ..Unit::default()
                };
                (x, draw() % 13000, draw() % 125000)
            })
            .collect();
        let measure = |f: fn(&Unit, u64, u64) -> bool| {
            let mut checksum = 0u64;
            let start = Instant::now();
            for _ in 0..8192 {
                for (u, cpu, wall) in black_box(&jobs) {
                    checksum += black_box(f(u, *cpu, *wall)) as u64;
                }
            }
            (start.elapsed().as_nanos(), checksum)
        };
        let rust = || measure(Unit::hard_over);
        let port = || measure(|r, c, w| lo_port::hard(r.measured_ms, r.budget_ms, c, w));
        println!("pair,rust_ns,repeat_ns,k_ns,checksum");
        for i in 0..12 {
            let (r, k, t) = if i % 2 == 0 {
                (rust(), port(), rust())
            } else {
                let (t, k, r) = (rust(), port(), rust());
                (r, k, t)
            };
            assert_eq!(r.1, k.1);
            assert_eq!(r.1, t.1);
            if i > 0 {
                println!("{i},{},{},{},{}", r.0, t.0, k.0, r.1);
            }
        }
        return;
    }
    let parts = [
        "",
        "a",
        "..",
        "/",
        "é",
        "🪐",
        "\0",
        "\n",
        "\t",
        " ",
        "\r",
        "\u{b}",
        "\u{c}",
        "-",
        "_",
        "x",
        "true",
        "command -v ",
        "test -x ",
        "loop/tables/units/",
        ".toml",
        "Cargo.lock",
        ".cargo/",
        "scripts/queue",
        "game",
        "gpu",
        "apple/world",
        "android/shell",
        "::",
        "foo.bar",
        "loop/tables/",
        "./",
        "-f",
        "-d",
        ":",
    ];
    let mut text = String::new();
    let mut tested = 0;
    for n in 0..1_000_000 {
        text.clear();
        for _ in 0..(1 + draw() % 8) {
            text.push_str(parts[(draw() as usize) % parts.len()]);
        }
        if n % 7 == 0 {
            text.insert_str(0, "loop/tables/units/");
            text.push_str(".toml");
        }
        if n % 7 == 1 {
            text.insert_str(0, "game/");
        }
        if n % 7 == 2 {
            text.insert_str(0, "command -v ");
        }
        if n % 7 == 3 {
            text.insert_str(0, "test -f ");
        }
        let s = text.as_str();
        u.gate = [None, Some(false), Some(true)][draw() as usize % 3];
        u.platform = [None, Some(Platform::Linux), Some(Platform::Macos)][draw() as usize % 3];
        let value = if n % 4 == 0 { draw() } else { draw() % 10000 };
        u.measured_ms = (n % 3 != 0).then_some(value);
        u.budget_ms = Some(draw() % 100000);
        let cpu = if n % 4 == 0 { draw() } else { draw() % 125000 };
        let wall = draw() % 130000;
        macro_rules! same {
            ($a:expr,$b:expr) => {
                assert_eq!($a, $b, "case {n} input {s:?} {u:?} cpu {cpu} wall {wall}")
            };
        }
        same!(u.gate(), lo_port::gate(u.gate));
        same!(u.hourly_host(), lo_port::host(u.platform));
        same!(u.price(), lo_port::price(u.measured_ms, u.budget_ms));
        same!(
            u.hard_over(cpu, wall),
            lo_port::hard(u.measured_ms, u.budget_ms, cpu, wall)
        );
        same!(file_unit(s), lo_port::file(s));
        same!(control(s), lo_port::control(s));
        same!(game_scope::game_path(s), lo_port::game(s));
        same!(blocking_policy::literal(s), lo_port::literal(s));
        same!(blocking_policy::lo_prepare(s), lo_port::prepare(s));
        tested += 1;
    }
    let events = budget::lo_generated_sweeps();
    let ranks=budget::lo_generated_ranks();
    let closures = lo_graph_compare();
    let triggers = lo_trigger_compare();
    let resources = lo_product_compare();
    let flags = blocking_policy::lo_flags_compare();
    let lookups = lo_lookup_compare();
    let wide = budget::lo_wide_compare();
    let commands = blocking_policy::lo_command_compare();
    let margins = budget::lo_margin_compare();
    let scoped = game_scope::lo_scope_compare();
    let reviews = blocking_policy::lo_review_compare();
    let routes = blocking_policy::lo_route_compare();
    let covered = blocking_policy::lo_covered_compare();
    let chain = blocking_policy::lo_chain_compare();
    let copied = budget::lo_copy_compare();
    let obs_warning_order = budget::lo_warning_compare();
    let obs_workspaces = game_scope::lo_workspace_compare();
    let obs_timing = lo_time_compare();
    let obs_declared = lo_declared_compare();
    let obs_selection = lo_selection_compare();
    let obs_definition = lo_definition_compare();
    let obs_limits = lo_limits_compare();
    let obs_projection = budget::lo_projection_compare();
    let obs_settings = lo_settings_compare();
    let points = budget::lo_events_compare();
    let ranges = budget::lo_index_compare();
    let membership = game_scope::lo_membership_compare();
    let (obs_decode, decode_deferred) = lo_decode_compare();
    let obs_report = budget::lo_report_compare();
    println!("{tested} {events} {ranks} {closures} {triggers} {resources} {flags} {lookups} {wide} {commands} {margins} {scoped} {reviews} {routes} {covered} {chain} {membership} {ranges} {points} {obs_settings} {obs_projection} {obs_limits} {obs_definition} {obs_selection} {obs_declared} {obs_timing} {obs_workspaces} {obs_warning_order} {copied} {obs_decode} {decode_deferred} {obs_report}");
}
