fn lo_tag(prefix: Option<usize>, accepted: bool) -> u64 {
    prefix.map_or(accepted as u64, |size| (size as u64) << 32 | 2)
}

fn lo_scope_inputs() -> Vec<Step> {
    let mut cases = Vec::new();
    let mut record = |assignments: &str, words: &str| {
        let split = |s: &str| s.split_ascii_whitespace().map(str::to_string).collect();
        cases.push(Step {
            joined: None,
            assignments: split(assignments),
            words: split(words),
        });
    };
    for s in ["","bun", "cargo","cargo test","cargo build","cargo run", "cargo b","test cargo", "cargo test -", "cargo test --", "cargo build -- -x", "cargo build -- %", "cargo build -- -- --", "cargo test -- ;", "cargo test -- £", "cargo test -x --", "cargo test --release -p game --manifest-path game/Cargo.toml",
        "bun test", "bin test game", "bun best game", "bun test game", "bun test gpu/a game/b", "bun test game/a other", "bun test game/$file", "bun test apple/world/..", "bun test android/shell", "bun test game/../../../other",
        "command -v python3 >/dev/null","command -v c++ >/dev/null","command -v cc >/dev/null",
        "command -v python3","command -V c++ >/dev/null","command -v c++ >/dev/null x",
        "command -v c++ >out", "x -v c++ >/dev/null",
        "python3 game/physics/core/tests/sweep/replay.py --gate","python3 game/physics/core/tests/sweep/replay.py --prepare",
        "python3 game/physics/core/tests/sweep/replay.py --run","python3 bad.py --gate",
        "python game/physics/core/tests/sweep/replay.py --gate", "python3 game/physics/core/tests/sweep/replay.py --gate a",
        "bun game/fixtures/arena-shooter/tests/wasm-pins.mjs ${CARGO_TARGET_DIR:-game/target}/wasm32-unknown-unknown/release/examples/arena_pins_wasm.wasm",
        "bun game/fixtures/arena-shooter/tests/wasm-pins.mjs path","bun a ${CARGO_TARGET_DIR:-game/target}/wasm32-unknown-unknown/release/examples/arena_pins_wasm.wasm"]{
        record("",s);
    }
    for ch in b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ-+0123456789" {
        for suffix in ["", "x"] {
            record("", &format!("cargo test -{}{suffix}", *ch as char));
        }
    }
    for name in [
        "CARGO_BUILD_JOBS",
        "CARGO_PROFILE_DEV_DEBUG",
        "CARGO_INCREMENTAL",
        "DEBUG",
        "",
        "CARGO_BUILD_JOB",
    ] {
        for value in [
            "",
            "0",
            "01",
            "+1",
            "-1",
            "1=2",
            "1.0",
            "0x1",
            "4294967295",
            "4294967296",
        ] {
            record(&format!("{name}={value}"), "cargo build -pfoo --flag");
        }
    }
    record(
        "CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=+2",
        "bun test game/file",
    );
    record(
        "CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=+2 BAD=no",
        "bun test game/file",
    );
    record("CARGO_INCREMENTAL", "cargo test -q");
    record("NO=CARGO_BUILD_JOBS=1", "cargo test -q");
    cases.push(Step {
        joined: None,
        assignments: Vec::new(),
        words: vec!["cargo".into(), "test".into(), String::new()],
    });
    cases
}
