// Link the unmodified package and harvest K checks. No K calls in this program.
use exact_data_actor_api::{DecodeBudget, StatelessCall, StatelessReply, WireMessage};
use exact_engine_js_carrier::{Carrier, Options, Scope};
use exact_js_ts_build::BuildMode;
use std::{path::Path, sync::Arc, time::Duration};
fn literal(data: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in data {
        s.push_str(&format!("\\x{b:02x}"))
    }
    s.push('"');
    s
}
fn test(name: &str) {
    println!("@export_abi\npub fn test_jc_{name}() -> bool:")
}
fn options() {
    let o = Options::default();
    let c = o.config;
    assert_eq!(
        o.mode,
        BuildMode::Development {
            skip_typecheck: false
        }
    );
    test("defaults");
    for (i, v) in [
        0,
        o.bundle_timeout.as_secs(),
        c.memory_limit_bytes as u64,
        c.runaway_timeout_ms,
        c.max_stack_bytes as u64,
        c.disable_eval as u64,
        c.freeze_intrinsics as u64,
    ]
    .into_iter()
    .enumerate()
    {
        println!("\tif jc_default({i})!={v}: return false");
    }
    println!("\treturn true");
    for mode in 0..3 {
        for hardening in 0..4 {
            let freeze = hardening & 1 != 0;
            let disable = hardening & 2 != 0;
            test(&format!("options_{mode}_{hardening}"));
            for (runaway, seconds, ns) in [
                (0, 0, 0),
                (0, 1, 0),
                (1, 0, 0),
                (1, 0, 1),
                (500, 30, 0),
                (10000, 60, 0),
                (u64::MAX, u64::MAX, 999999999),
            ] {
                let mut opt = Options::default();
                opt.mode = match mode {
                    2 => BuildMode::Release,
                    _ => BuildMode::Development {
                        skip_typecheck: mode == 1,
                    },
                };
                opt.config.runaway_timeout_ms = runaway;
                opt.config.freeze_intrinsics = freeze;
                opt.config.disable_eval = disable;
                opt.bundle_timeout = Duration::new(seconds, ns);
                let counts = opt.counts.clone();
                let result = Carrier::start(
                    Path::new("."),
                    vec![],
                    opt,
                    Arc::new(|_| panic!()),
                    |_| panic!(),
                );
                let answer = match result {
                    Ok(c) => {
                        drop(c);
                        let w = counts.read();
                        assert_eq!((w.threads, w.joined, w.bundles, w.asked), (1, 1, 0, 0));
                        0
                    }
                    Err(s) if s.contains("runaway backstop") => 1,
                    Err(s) if s.contains("bundle deadline") => 2,
                    Err(s) if s.contains("freeze_intrinsics") => 3,
                    Err(s) => panic!("{s}"),
                };
                println!("\tif jc_admit(mode: {mode},runaway: {runaway},seconds: {seconds},ns: {ns},freeze: {freeze},disable: {disable})!={answer}: return false");
            }
            println!("\treturn true");
        }
    }
}
fn names() -> Vec<String> {
    let mut names = std::collections::BTreeSet::new();
    for file in [
        "src/tests.rs",
        "tests/module_only.rs",
        "tests/local_modules.rs",
        "tests/account_ibex.rs",
        "tests/hostless_ibex.rs",
    ] {
        let path = Path::new(env!("RUST_TREE"))
            .join("engine/js-carrier")
            .join(file);
        for line in std::fs::read_to_string(path).unwrap().lines() {
            for pat in [
                "export const ",
                "export function ",
                "export async function ",
                "source: \"",
            ] {
                if let Some((_, tail)) = line.split_once(pat) {
                    let n: String = tail
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    if !n.is_empty() {
                        names.insert(n);
                    }
                }
            }
        }
    }
    for n in [
        "exactAccount",
        "exactSignIn",
        "exactSignOut",
        "exactDelivery",
        "exactTime",
        "exactViewport",
        "exactAccountX",
        "π",
        "",
    ] {
        names.insert(n.into());
    }
    names.into_iter().collect()
}
fn scopes() {
    let mut r = 0x5eed_u64;
    for i in 0..16 {
        r = r.wrapping_mul(6364136223846793005).wrapping_add(1);
        let s = Scope {
            door: (r as u128) << 64 | (!r) as u128,
            generation: r,
            login: !r,
        };
        test(&format!("identity_{i}"));
        println!("\tvar a: FixedArray[u64,4]=fixed_new()\n\tvar b: FixedArray[u64,4]=fixed_new()");
        let words = |x: Scope| {
            format!(
                "hi: {},lo: {},generation: {},login: {}",
                x.door >> 64,
                x.door as u64,
                x.generation,
                x.login
            )
        };
        println!(
            "\tif not jc_scope({},edit dst: a.as_mut_slice()): return false",
            words(s)
        );
        for t in [
            s,
            Scope {
                door: s.door ^ 1,
                ..s
            },
            Scope {
                door: s.door ^ (1 << 127),
                ..s
            },
            Scope {
                generation: !r,
                ..s
            },
            Scope { login: r, ..s },
        ] {
            println!(
                "\tif not jc_scope({},edit dst: b.as_mut_slice()): return false",
                words(t)
            );
            println!(
                "\tif jc_same(a: a.as_slice(),b: b.as_slice())!={}: return false",
                s == t
            );
        }
        println!("\treturn true");
    }
}
fn main() {
    options();
    scopes();
    let names = names();
    test("sources");
    for n in &names {
        println!(
            "\tif jc_source(name: {},module_row: false,fetch: false)!={}: return false",
            literal(n.as_bytes()),
            !exact_plan::host_owned_source(n)
        );
    }
    println!("\treturn true");
    for (i, n) in names.into_iter().enumerate() {
        let k = u64::MAX - i as u64;
        let args = exact_plan::Value::list(vec![exact_plan::Value::str(&n)]).to_bytes();
        let data = [n.as_bytes(), &args].concat();
        for kind in [1, 3, 4] {
            let msg = match kind {
                1 => WireMessage::StatelessCall(StatelessCall {
                    correlation: k,
                    grant_id: k,
                    export_name: n.clone(),
                    args_bytes: args.clone(),
                }),
                3 => WireMessage::StatelessReply(StatelessReply {
                    correlation: k,
                    ok: true,
                    value_bytes: args.clone(),
                    error_text: String::new(),
                }),
                _ => WireMessage::StatelessReply(StatelessReply {
                    correlation: k,
                    ok: false,
                    value_bytes: vec![],
                    error_text: n.clone(),
                }),
            };
            let encoded = msg.encode().unwrap();
            let (grant, split, packed) =
                match WireMessage::decode(&encoded, &DecodeBudget::default()).unwrap() {
                    WireMessage::StatelessCall(c) => {
                        assert_eq!(k, c.correlation);
                        (c.grant_id, c.export_name.len(), data.as_slice())
                    }
                    WireMessage::StatelessReply(r) => {
                        assert_eq!(k, r.correlation);
                        (
                            r.ok as u64,
                            r.value_bytes.len(),
                            if r.ok { args.as_slice() } else { n.as_bytes() },
                        )
                    }
                    _ => unreachable!(),
                };
            test(&format!("wire_{kind}_{i}"));
            println!("\treturn jc_check_frame(kind: {kind},key: {k},grant: {grant},split: {split},packed: {},encoded: {})",literal(packed),literal(&encoded));
        }
    }
}
