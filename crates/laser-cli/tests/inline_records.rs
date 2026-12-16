//! @ref LLP 0036.002#revised-trial-without-syntax — standalone and uncached.
use std::{fs, process::Command};

const SOURCE: &str = "record Step:
  next: u32

fn step(i: u32) -> Step:
  facets no_gc
  return Step(next: i+1)

pub fn sum(n: u32) -> u32:
  facets no_gc, fuel
  var s: u32=0
  for i in 0..<n:
    let value=step(i:)
    s+=value.next
  return s
";

#[test]
fn inline_records_never_falls_through_to_another_route() {
    let dir = std::env::temp_dir().join(format!("laser-inline-cli-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("probe.lsrk"), SOURCE).unwrap();
    let lean = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    let run = |args: &[&str], ok: bool| {
        let out = Command::new(env!("CARGO_BIN_EXE_laser"))
            .current_dir(&dir)
            .env("LASER_CACHE_DIR", dir.join("cache"))
            .env("LASER_LEAN_CHECK", &lean)
            .args(args)
            .output()
            .unwrap();
        let log = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.success(), ok, "{args:?}: {log}");
        log
    };
    let args = [
        "build",
        "probe.lsrk",
        "--release",
        "--emit-abi",
        "trial",
        "--json",
        "--inline-records",
    ];
    for flag in [
        "--inline-records",
        "--inline-records=yes",
        "--thin-lto",
        "--dev",
        "--tier1-only",
        "--owner",
        "--guard-loops",
        "--guard-sums",
        "--asm",
        "--target=wasm32",
        "--exe",
    ] {
        let mut invalid = args.to_vec();
        invalid.push(flag);
        run(&invalid, false);
    }
    for cmd in ["run", "check", "test", "bridge"] {
        let mut invalid = args;
        invalid[0] = cmd;
        run(&invalid, false);
    }
    run(
        &[
            "build",
            "probe.lsrk",
            "--inline-records",
            "--emit-abi",
            "trial",
        ],
        false,
    );
    run(
        &[
            "build",
            "probe.lsrk",
            "--release",
            "--inline-records=yes",
            "--emit-abi",
            "trial",
        ],
        false,
    );
    assert!(!dir.join("trial").exists());
    let ordinary = |name| {
        run(
            &[
                "build",
                "probe.lsrk",
                "--release",
                "--emit-abi",
                name,
                "--json",
            ],
            true,
        )
    };
    assert!(ordinary("plain").contains("\"cache_hit\":false"));
    let log = run(&args, true);
    assert!(
        log.contains("\"trusted_inline_record_hints\":[\"step\"]"),
        "{log}"
    );
    assert!(log.contains("\"verification_mode\":\"lean4\""));
    assert!(!log.contains("cache_hit"));
    assert!(ordinary("repeat").contains("\"cache_hit\":true"));
    for name in ["plain", "trial", "repeat"] {
        let c = fs::read_to_string(dir.join(name).join("probe.c")).unwrap();
        assert_eq!(
            c.contains("static LASER_ALWAYS_INLINE uint32_t laser_step("),
            name == "trial"
        );
    }
    fs::remove_dir_all(dir).unwrap();
}
