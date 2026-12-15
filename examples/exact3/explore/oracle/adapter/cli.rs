use exact_explore::*;
use exact_model::{fixtures::Fixture, Model, Schedule};
use std::process::{Command, ExitCode};
fn main() -> ExitCode {
    let mut q = [0u64; 14];
    let mut m = vec![0; 4096];
    let mut input: Vec<_> = std::env::args()
        .skip(1)
        .flat_map(|s| s.into_bytes().into_iter().chain([0]))
        .collect();
    loop {
        let mut next = q;
        let request = explore_cli(&mut m, &mut next, &input).unwrap();
        if request == 99 {
            let size = (m.len() * 2).min(u32::MAX as usize);
            assert!(size > m.len(), "CLI region exceeds K slice limit");
            m.resize(size, 0);
            continue;
        }
        q = next;
        let (start, end) = (q[9] as usize, (q[9] + q[10]) as usize);
        if request == 95 {
            // Use the original Rust range diagnostic with the K-selected bounds.
            let _ = &std::str::from_utf8(&input).unwrap()[start..q[10] as usize];
            unreachable!();
        }
        let text = || String::from_utf8(m[start..end].iter().map(|&x| x as u8).collect()).unwrap();
        if request == 0 {
            println!("{}", text());
            return ExitCode::from(q[8] as u8);
        }
        q[8] = 0;
        input.clear();
        match request {
            1 | 2 | 4 => {
                let app = Fixture::from_id(q[4] as _).unwrap();
                let factory = |mode| Model::new(app, 100, mode);
                let failure = if request == 4 {
                    replay(&factory, &Schedule::from_text(&text()).unwrap())
                } else {
                    let e = if request == 1 {
                        exhaustive(&factory, app, q[1] as _)
                    } else {
                        random(&factory, app, q[2], q[3] as _)
                    };
                    q[12] = e.states as _;
                    q[13] = e.transitions as _;
                    q[7] = e.bound as _;
                    e.failure
                };
                if let Some(f) = failure {
                    q[8] = 1;
                    q[11] = f.schedule.seed;
                    input =
                        format!("{:?}\0{}\0{}", f.law, f.detail, f.schedule.to_text()).into_bytes();
                }
            }
            3 => match std::fs::read_to_string(text()) {
                Ok(s) => input = s.into_bytes(),
                Err(e) => {
                    q[8] = 1;
                    input = e.to_string().into_bytes()
                }
            },
            5 => {
                let binary = std::env::var_os("K_MODEL_TEST")
                    .or_else(|| option_env!("K_MODEL_TEST").map(Into::into));
                let mut process = if let Some(path) = &binary {
                    Command::new(path)
                } else {
                    let mut c = Command::new("cargo");
                    c.args(["test", "--offline", "--locked", "-p", "exact-model"])
                        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));
                    c
                };
                process.arg("mutants_are_found_with_minimal_schedules");
                if binary.is_none() {
                    process.arg("--");
                }
                match process.arg("--nocapture").output() {
                    Err(e) => {
                        q[8] = 1;
                        input = e.to_string().into_bytes()
                    }
                    Ok(r) => {
                        if std::str::from_utf8(&r.stdout).is_err() {
                            q[8] = 3
                        } else if !r.status.success() {
                            q[8] = 2;
                            input = String::from_utf8_lossy(&r.stderr).into_owned().into_bytes()
                        } else {
                            input = r.stdout
                        }
                    }
                }
            }
            _ => panic!("invalid K CLI request {request}"),
        }
    }
}
