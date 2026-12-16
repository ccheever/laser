use exact_loop::checks::{check, default_deny, CheckOptions};
use exact_loop::hourly::{hourly_with_selection, Pruning, Tier};
use exact_loop::queue::{self, SubmitOptions};
use exact_loop::{gate_report, GateOptions};
use serde_json::Value;
use std::{path::PathBuf, time::Duration};
#[path = "cli.rs"]
mod k;
include!("loans.rs");
include!("rank.rs");

fn dispatch(
    input: &str,
    s: &[u64],
    current: PathBuf,
    message_file: String,
) -> Result<Value, String> {
    let part = |i: usize| (s[i] != u64::MAX).then(|| view(input, s[i]));
    let list = || {
        s[42..42 + s[39] as usize]
            .iter()
            .map(|&p| view(input, p).to_owned())
            .collect::<Vec<_>>()
    };
    match s[17] {
        7 => return exact_loop::measure::selections(&current, (s[38] != 0).then_some(s[37])),
        8 => return exact_loop::measure::measure(&current, &list(), s[22] != 0),
        9 => return exact_loop::lockfiles::check(&current),
        10 => return exact_loop::defects::run(&current, &list()),
        11 => return exact_loop::hourly::refresh_apple_trace(&current, &list()),
        _ => {}
    }
    let root = part(23).map_or_else(|| current.clone(), PathBuf::from);
    let cache = part(24)
        .map(|p| current.join(p))
        .or_else(|| std::env::var_os("EXACT3_GATE_CACHE").map(PathBuf::from))
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_default()
                .join(".cache/exact3/gate")
        });
    let deny = part(25)
        .map(|p| {
            if s[17] <= 2 {
                current.join(p)
            } else {
                PathBuf::from(p)
            }
        })
        .or_else(default_deny);
    match s[17] {
        1 => Ok(serde_json::to_value(gate_report(&GateOptions {
            root,
            cache,
            deny,
            base: part(26).unwrap_or("main").into(),
            budget: Duration::from_millis(s[20]),
            build_budget: Duration::from_millis(s[21]),
            all: s[22] != 0,
            remeasure: part(28).map(String::from),
            build_files: exact_loop::BUILD_FILES,
        }))
        .unwrap()),
        2 => {
            let mut value = serde_json::to_value(check(&CheckOptions {
                root,
                deny,
                range: part(27).map(String::from),
            })?)
            .unwrap();
            if s[22] != 0 {
                value.as_object_mut().unwrap().remove("findings");
            }
            Ok(value)
        }
        3..=5 => {
            let opts = SubmitOptions {
                root,
                cache,
                deny,
                branch: part(29).unwrap().into(),
                message: part(32).map_or(message_file, String::from),
                owner: part(30).unwrap_or_default().into(),
                owner_override: part(31).map(String::from),
            };
            let v = match s[17] {
                3 => queue::check(&opts, s[22] != 0),
                4 => queue::submit(&opts),
                _ => queue::check_admission(&opts, s[22] != 0),
            };
            for m in &v.budget_misses {
                let line = render(|dst| {
                    k::lo_cli_miss(
                        m.unit.as_bytes(),
                        m.observed_ms,
                        m.measured_ms,
                        v.landed.is_some(),
                        v.cost.units_run != 0,
                        dst,
                    )
                    .unwrap()
                });
                if !line.is_empty() {
                    eprintln!("{line}");
                }
            }
            if v.landed.is_some() {
                let line = render(|dst| {
                    k::lo_cli_landing(
                        v.wall_ms,
                        v.cost.units_run as u64,
                        v.cost.units_reused as u64,
                        v.budget_misses.len() as u64,
                        v.phase_seconds["ref_update"].to_bits(),
                        cfg!(cli_checked),
                        dst,
                    )
                    .unwrap()
                });
                assert!(!line.is_empty());
                eprintln!("{line}");
                if v.cost.units_run != 0 {
                    let gate = v
                        .gate
                        .as_ref()
                        .expect("a landing has an integrated gate verdict");
                    let attempts = gate.verdict.unit_times.iter().map(|t| {
                        (
                            t.unit.as_str(),
                            UnitCost {
                                total_ms: k::lo_cli_millis(
                                    t.build_seconds.to_bits(),
                                    t.test_seconds.to_bits(),
                                    true,
                                )
                                .unwrap(),
                                prerequisite_steps_ms: t.prerequisite_steps_ms,
                                estimated_waiting_ms: t.estimated_waiting_ms,
                            },
                        )
                    });
                    for (name, c) in largest_unit_costs(attempts) {
                        eprintln!(
                            "{}",
                            render(|dst| k::lo_cli_cost(
                                name.as_bytes(),
                                c.total_ms,
                                c.prerequisite_steps_ms,
                                c.estimated_waiting_ms,
                                dst
                            )
                            .unwrap())
                        );
                    }
                }
            }
            Ok(serde_json::to_value(&v).unwrap())
        }
        6 => {
            let prune = match s[34] {
                0 => Pruning::BeforeRun,
                1 => Pruning::Skip,
                _ => Pruning::Only,
            };
            if let Some((record, path)) =
                hourly_with_selection(&root, &cache, prune, (Tier::EVERY[s[35] as usize], &list()))?
            {
                let mut value = serde_json::to_value(&record).unwrap();
                value["path"] = path.to_string_lossy().into();
                return Ok(value);
            }
            let msg = render(|dst| k::lo_cli_empty(s[34] as u32, s[35] as u32, dst).unwrap());
            Ok(if msg.is_empty() {
                Value::Null
            } else {
                Value::String(msg)
            })
        }
        _ => unreachable!(),
    }
}

fn execute(args: &[String]) -> Result<Value, String> {
    let input = args
        .iter()
        .flat_map(|a| a.chars().chain(['\0']))
        .collect::<String>();
    let mut s = vec![0; 42 + args.len()];
    let mut reply = Vec::new();
    let mut current = PathBuf::new();
    let mut file = String::new();
    let mut value = Value::Null;
    let mut failure = None;
    loop {
        let op = k::lo_cli_step(
            u32::from(!reply.is_empty()),
            5,
            input.as_bytes(),
            &mut s,
            &mut [],
            &reply,
        )
        .unwrap();
        if op == 0 {
            if let Some(e) = failure {
                return Err(e);
            }
            if s[11] == 0 {
                return Ok(value);
            }
            return Err(render(|dst| {
                k::lo_cli_reason(s[15] as u32, input.as_bytes(), s[19], s[40], dst).unwrap()
            }));
        }
        reply = completion(&s);
        let arg = &input[s[7] as usize..][..s[8] as usize];
        let r = match (op, s[4]) {
            (17, _) => std::env::current_dir()
                .map(|p| current = p)
                .map_err(|e| e.to_string()),
            (3, _) => std::fs::read_to_string(arg)
                .map(|m| file = m)
                .map_err(|e| e.to_string()),
            (20, 12) => Tier::parse(arg).map(|v| reply[1] = v as u64),
            (20, _) => dispatch(
                &input,
                &s,
                std::mem::take(&mut current),
                std::mem::take(&mut file),
            )
            .map(|v| value = v),
            _ => unreachable!(),
        };
        if let Err(e) = r {
            failure = Some(e);
            reply[2] = 1;
        }
    }
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let value = match execute(&args) {
        Ok(v) => v,
        Err(reason) => {
            let cmd = args.first().map_or("", String::as_str);
            println!(
                "{}",
                render(|dst| k::lo_cli_failure(cmd.as_bytes(), reason.as_bytes(), dst).unwrap())
            );
            std::process::exit(1);
        }
    };
    let direct = value["record"].as_str();
    let nested = value["gate"]["record"].as_str();
    let code = value["unavailable_exit"].as_i64();
    let decision = k::lo_cli_finish(
        value.is_null(),
        value.is_string(),
        value["passed"] == true,
        direct.is_some(),
        nested.is_some(),
        code.is_some(),
        code.unwrap_or_default() as u64,
    )
    .unwrap();
    if decision >> 32 == 0 {
        return;
    }
    if let Some(message) = value.as_str() {
        println!("{message}");
    } else {
        println!("{value}");
    }
    if decision >> 32 > 1 {
        let path = if decision >> 32 == 3 { direct } else { nested }.unwrap();
        eprintln!(
            "{}",
            render(|dst| k::lo_cli_record(path.as_bytes(), dst).unwrap())
        );
    }
    if decision as i32 != 0 {
        std::process::exit(decision as i32);
    }
}
