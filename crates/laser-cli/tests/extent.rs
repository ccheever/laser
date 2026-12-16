//! @ref LLP 0034.011#range-proof — prove the actual CheckIr body and also
//! compile the generated C for an Arm64 environment with no OS headers.
use std::{fs, path::Path, process::Command};

const SOURCE: &str = include_str!("../../../examples/extent.lsrk");
const SPEC: &str = include_str!("../../../examples/extent.lean.in");

fn run(cmd: &mut Command) -> String {
    let output = cmd.output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "{cmd:?}\n{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    stdout
}

#[test]
fn freestanding_extent() {
    let dir = std::env::temp_dir().join(format!("laser-extent-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let checker = laser_verify::find_lean_check_bin()
        .unwrap()
        .canonicalize()
        .unwrap();
    let laser = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_laser"));
        cmd.current_dir(&dir)
            .env("LASER_LEAN_CHECK", &checker)
            .env("LASER_DUMP_LSRW", dir.join("extent.lsrw"))
            .env("LASER_CACHE_DIR", dir.join("cache"));
        cmd
    };
    fs::write(dir.join("extent.lsrk"), SOURCE).unwrap();
    run(laser().args(["verify", "extent.lsrk", "--lean", "--json"]));
    run(Command::new(&checker).current_dir(&dir).args([
        "extent.lsrw",
        "--emit-kernel",
        "Extent.lean",
    ]));
    let path = dir.join("Extent.lean");
    let kernel = fs::read_to_string(&path).unwrap();
    fs::write(&path, format!("{kernel}\n{SPEC}")).unwrap();
    let proof = run(Command::new("lake")
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lean/LaserCheck"))
        .args(["env", "lean", "-DmaxHeartbeats=2000000"])
        .arg(&path));
    assert!(
        proof.contains("'extent_correct' depends on axioms") && !proof.contains("sorryAx"),
        "{proof}"
    );

    run(laser().args([
        "build",
        "extent.lsrk",
        "--lean",
        "--release",
        "--emit-abi",
        ".",
        "--static-lib",
        "libextent.a",
    ]));
    // No forced scalar macro. NEON must follow the target feature set.
    for option in [
        "-mgeneral-regs-only",
        "-march=armv8-a+nosimd",
        "-march=armv8-a+simd",
    ] {
        run(Command::new("clang").current_dir(&dir).args([
            "--target=aarch64-none-elf",
            "-std=c11",
            "-O3",
            "-ffreestanding",
            "-DLASER_FREESTANDING",
            "-fno-builtin",
            option,
            "-c",
            "extent.c",
            "-o",
            "extent.o",
        ]));
    }

    // Both constants are legitimate results. Even a wrong refusal can
    // satisfy the no-trap check, so it must remain visible to the proof.
    fs::write(
        dir.join("extent.lsrk"),
        SOURCE.replace("return false", "return true"),
    )
    .unwrap();
    fs::remove_file(dir.join("extent.lsrw")).unwrap();
    run(laser().args(["verify", "extent.lsrk", "--lean", "--json"]));
    let mutated = fs::read_to_string(dir.join("extent.lsrw")).unwrap();
    assert!(mutated.contains("(ret (lit 1 u32))"), "{mutated}");
    fs::remove_dir_all(dir).unwrap();
}
