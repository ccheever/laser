// [inferred] Build exclusively from hash-verified supplied archives, without external Rust crates.
// @ref LLP 0002.003#36-benchmark-discipline — pinned incumbent, native flags, same emitted source at O3/O0
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
fn run(c: &mut Command) -> String {
    let o = c.output().unwrap_or_else(|e| panic!("{c:?}: {e}"));
    assert!(
        o.status.success(),
        "{c:?}\n{}\n{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout).unwrap()
}
fn archive(out: &Path, name: &str, objects: &[PathBuf]) {
    let path = out.join(format!("lib{name}.a"));
    if path.exists() {
        fs::remove_file(&path).unwrap();
    }
    run(Command::new("ar").arg("crs").arg(path).args(objects));
    println!("cargo:rustc-link-lib=static={name}");
}
fn field(source: &str, name: &str, field: &str) -> String {
    source
        .split(&format!("struct {name} {{\n"))
        .nth(1)
        .unwrap()
        .split("};")
        .next()
        .unwrap()
        .lines()
        .find_map(|line| {
            let (ty, actual) = line.trim().strip_suffix(';')?.rsplit_once(' ')?;
            (actual.trim_start_matches('*') == field).then(|| ty.trim_end_matches('*').to_owned())
        })
        .unwrap()
}
fn main() {
    let here = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rerun-if-changed=build.rs");
    let tar = here.join("../bench/raw/supplied/simdjson-5.0.4.tgz");
    println!("cargo:rerun-if-changed={}", tar.display());
    let hash = run(Command::new("shasum").args(["-a", "256"]).arg(&tar));
    assert_eq!(
        hash.split_whitespace().next().unwrap(),
        "827417bcf88309df170962e7bd1b4b4a4992d5d4e5cb82a0442ada9530e916d2"
    );
    let upstream = out.join("simdjson");
    fs::create_dir_all(&upstream).unwrap();
    run(Command::new("tar")
        .arg("-xzf")
        .arg(&tar)
        .arg("-C")
        .arg(&upstream)
        .arg("--strip-components=1"));
    let vendor = upstream.join("singleheader");
    let mut objects = Vec::new();
    for source in [
        vendor.join("simdjson.cpp"),
        here.join("simdjson_bridge.cpp"),
    ] {
        if source.starts_with(&here) {
            println!("cargo:rerun-if-changed={}", source.display());
        }
        let object = out.join(source.file_name().unwrap()).with_extension("o");
        run(Command::new("clang++")
            .args([
                "-std=c++17",
                "-O3",
                "-mcpu=native",
                "-DNDEBUG",
                "-fPIC",
                "-c",
            ])
            .arg(source)
            .arg("-I")
            .arg(&vendor)
            .arg("-o")
            .arg(&object));
        objects.push(object);
    }
    archive(&out, "json_simdjson", &objects);
    println!("cargo:rustc-link-lib=c++");
    let mut leaves = Vec::new();
    for source in [
        here.join("../proto/stage1.s"),
        here.join("../proto/strings.s"),
        here.join("../../utf8/arm-d/validate.s"),
    ] {
        println!("cargo:rerun-if-changed={}", source.display());
        let object = out.join(source.file_name().unwrap()).with_extension("o");
        run(Command::new("clang")
            .arg("-c")
            .arg(source)
            .arg("-o")
            .arg(&object));
        leaves.push(object);
    }
    archive(&out, "json_words", &leaves);
    let package = here.join("../arm-c");
    for name in [
        "main.lsr",
        "parser.lsr",
        "number.lsr",
        "utf8.lsr",
        "package.json",
        "bridge.c.in",
    ] {
        println!("cargo:rerun-if-changed={}", package.join(name).display());
    }
    println!("cargo:rerun-if-env-changed=LASER_BIN");
    let laser = env::var_os("LASER_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| here.join("../../../target/debug/laser"));
    println!("cargo:rerun-if-changed={}", laser.display());
    let native = out.join("laser-native");
    run(Command::new(laser)
        .arg("build")
        .arg(&package)
        .args(["--target", "native", "--emitter", "c", "--out"])
        .arg(&native));
    let source = fs::read_to_string(native.join("main.c")).unwrap();
    let signature = source
        .lines()
        .find(|s| s.starts_with("static ") && s.contains(" f_json_parse("))
        .expect("Laser entry ABI");
    let (ret, params) = signature
        .strip_prefix("static ")
        .unwrap()
        .split_once(" f_json_parse(")
        .unwrap();
    let params: Vec<_> = params
        .trim_end_matches(';')
        .trim_end_matches(')')
        .split(", ")
        .collect();
    assert_eq!(params.len(), 6);
    let ty = |i: usize| params[i].split_whitespace().next().unwrap().to_owned();
    let mut wrapper = fs::read_to_string(package.join("bridge.c.in")).unwrap();
    for (key, value) in [
        ("@VIEW@", ty(0)),
        ("@OUT@", ret.to_owned()),
        ("@INDEX_LIST@", ty(3)),
        ("@EVENT_LIST@", ty(4)),
        ("@BYTE_LIST@", ty(5)),
        ("@EVENT@", field(&source, &ty(4), "ptr")),
    ] {
        wrapper = wrapper.replace(key, &value);
    }
    let bridge = native.join("bridge.c");
    fs::write(&bridge, wrapper).unwrap();
    for level in ["3", "0"] {
        let name = format!("json_laser_o{level}");
        let object = out.join(format!("{name}.o"));
        run(Command::new("clang")
            .args([
                "-std=c11",
                &format!("-O{level}"),
                "-mcpu=native",
                "-ffp-contract=off",
                "-fPIC",
                "-w",
                "-c",
            ])
            .arg(format!("-DJSON_ENTRY={name}"))
            .arg(&bridge)
            .arg("-o")
            .arg(&object));
        archive(&out, &name, &[object]);
    }
    fs::write(out.join("build-flags.txt"),"Rust: release + RUSTFLAGS=-C target-cpu=native\nsimdjson: clang++ -std=c++17 -O3 -mcpu=native -DNDEBUG -fPIC\nLaser: clang -std=c11 -O3|-O0 -mcpu=native -ffp-contract=off -fPIC\n").unwrap();
}
