// @ref LLP 0002.003#35-where-the-speed-comes-from-and-the-bars — compare system C optimization levels
use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

fn run(command: &mut Command) {
    let output = command
        .output()
        .unwrap_or_else(|e| panic!("{command:?}: {e}"));
    assert!(
        output.status.success(),
        "{command:?}\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn archive(out: &Path, name: &str, objects: &[PathBuf]) {
    let library = out.join(format!("lib{name}.a"));
    if library.exists() {
        std::fs::remove_file(&library).unwrap();
    }
    run(Command::new("ar").arg("crs").arg(&library).args(objects));
    println!("cargo:rustc-link-lib=static={name}");
}

fn main() {
    let here = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rerun-if-changed=build.rs");
    if env::var_os("CARGO_FEATURE_SIMDUTF").is_some() {
        let vendor = here.join("../vendor/simdutf");
        let bridge = here.join("simdutf_bridge.cpp");
        let mut objects = vec![];
        for source in [vendor.join("simdutf.cpp"), bridge] {
            println!("cargo:rerun-if-changed={}", source.display());
            let object = out.join(source.file_name().unwrap()).with_extension("o");
            run(Command::new("clang++")
                .args([
                    "-O3",
                    "-mcpu=native",
                    "-std=c++17",
                    "-DNDEBUG",
                    "-fPIC",
                    "-c",
                ])
                .arg(&source)
                .arg("-I")
                .arg(&vendor)
                .arg("-o")
                .arg(&object));
            objects.push(object);
        }
        println!(
            "cargo:rerun-if-changed={}",
            vendor.join("simdutf.h").display()
        );
        archive(&out, "utf8_simdutf", &objects);
        println!("cargo:rustc-link-lib=c++");
    }
    if env::var_os("CARGO_FEATURE_LASER").is_some() {
        build_laser(&here, &out);
    }
    if env::var_os("CARGO_FEATURE_PROTO").is_some() {
        // @ref LLP 0002.003#34-producers — independently assembled prototype, not yet proved.
        assert_eq!(env::var("TARGET").unwrap(), "aarch64-apple-darwin");
        println!("cargo:rerun-if-env-changed=UTF8_PROTO_ASM");
        let source = env::var_os("UTF8_PROTO_ASM")
            .map(PathBuf::from)
            .unwrap_or_else(|| here.join("../arm-d/validate.s"));
        println!("cargo:rerun-if-changed={}", source.display());
        let object = out.join("utf8_proto.o");
        run(Command::new("clang")
            .arg("-c")
            .arg(&source)
            .arg("-o")
            .arg(&object));
        archive(&out, "utf8_proto", &[object]);
    }
}

fn build_laser(here: &Path, out: &Path) {
    let package = here.join("../arm-c");
    println!("cargo:rerun-if-env-changed=LASER_BIN");
    let laser = env::var_os("LASER_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| here.join("../../../target/debug/laser"));
    println!("cargo:rerun-if-changed={}", laser.display());
    for name in ["package.json", "validate.lsr", "main.lsr", "bridge.c"] {
        println!("cargo:rerun-if-changed={}", package.join(name).display());
    }
    let native = out.join("laser-native");
    run(Command::new(&laser)
        .arg("build")
        .arg(&package)
        .args(["--target", "native", "--emitter", "c", "--out"])
        .arg(&native));
    // [observed] The emitter writes static functions and a main (emit_c.rs).
    // Include its untouched output in a bridge TU to expose just the validator.
    let generated = native.join("main.c");
    let bridge = std::fs::read_to_string(package.join("bridge.c")).unwrap();
    let source = std::fs::read_to_string(&generated).unwrap();
    assert!(
        source.contains("static bool f_validate("),
        "emitter validator ABI changed"
    );
    let wrapper = out.join("laser_bridge.c");
    std::fs::write(
        &wrapper,
        bridge.replace("@GENERATED_C@", generated.to_str().unwrap()),
    )
    .unwrap();
    for level in ["3", "0"] {
        let name = format!("utf8_laser_o{level}");
        let object = out.join(format!("{name}.o"));
        run(Command::new("clang")
            .args([
                "-std=c11",
                &format!("-O{level}"),
                "-ffp-contract=off",
                "-mcpu=native",
                "-fPIC",
                "-w",
                "-c",
            ])
            .arg(format!("-DUTF8_ENTRY={name}"))
            .arg(&wrapper)
            .arg("-o")
            .arg(&object));
        archive(out, &name, &[object]);
    }
}
