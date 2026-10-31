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
    run(Command::new(&laser)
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
    build_stage2(&here, &out, &laser);
    fs::write(out.join("build-flags.txt"),"Rust: release + RUSTFLAGS=-C target-cpu=native\nsimdjson: clang++ -std=c++17 -O3 -mcpu=native -DNDEBUG -fPIC\nLaser: clang -std=c11 -O3|-O0 -mcpu=native -ffp-contract=off -fPIC\n").unwrap();
}

// [inferred] The optional object implements only the fixed string-copy leaf.
// The ordinary ceiling is untouched; erased-check copies have a separate diagnostic ABI.
fn build_stage2(here: &Path, out: &Path, laser: &Path) {
    let package = here.join("../proto/stage2");
    for entry in fs::read_dir(&package).unwrap() {
        let path = entry.unwrap().path();
        if path
            .extension()
            .is_some_and(|e| e == "lsr" || e == "json" || e == "in")
        {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
    let native = out.join("stage2-native");
    run(Command::new(laser)
        .arg("build")
        .arg(&package)
        .args(["--target", "native", "--emitter", "c", "--out"])
        .arg(&native));
    let mut source = fs::read_to_string(native.join("main.c")).unwrap();
    let signature = source
        .lines()
        .find(|s| s.starts_with("static ") && s.contains(" f_json_stage2("))
        .expect("stage-2 entry ABI")
        .to_owned();
    let (ret, params) = signature
        .strip_prefix("static ")
        .unwrap()
        .split_once(" f_json_stage2(")
        .unwrap();
    let params: Vec<_> = params
        .trim_end_matches(';')
        .trim_end_matches(')')
        .split(", ")
        .collect();
    assert_eq!(params.len(), 7);
    let ty = |i: usize| params[i].split_whitespace().next().unwrap().to_owned();
    let mut wrapper = fs::read_to_string(package.join("bridge.c.in")).unwrap();
    for (key, value) in [
        ("@VIEW@", ty(0)),
        ("@OUT@", ret.to_owned()),
        ("@INDEX_LIST@", ty(2)),
        ("@TAPE_LIST@", ty(4)),
        ("@BYTE_LIST@", ty(5)),
    ] {
        wrapper = wrapper.replace(key, &value);
    }
    println!("cargo:rerun-if-env-changed=JSON_STRING_LEAF_OBJECT");
    let leaf = env::var_os("JSON_STRING_LEAF_OBJECT").map(PathBuf::from);
    let leaf_description = if let Some(path) = &leaf {
        let hash = run(Command::new("shasum").args(["-a", "256"]).arg(path));
        format!(
            "extern json_string_scan; object sha256 {}",
            hash.split_whitespace().next().unwrap()
        )
    } else {
        "scalar Laser fallback".to_owned()
    };
    println!("cargo:rustc-env=JSON_PROTOTYPE_LEAF={leaf_description}");
    if let Some(path) = &leaf {
        println!("cargo:rerun-if-changed={}", path.display());
        let needle = "static uint64_t f_json_string_scan(";
        let start = source
            .match_indices(needle)
            .map(|(i, _)| i)
            .find(|&i| source[i..].find('{').unwrap() < source[i..].find(';').unwrap())
            .unwrap();
        let body = start + source[start..].find('{').unwrap();
        let mut depth = 1;
        let mut end = body + 1;
        while depth != 0 {
            match source.as_bytes()[end] {
                b'{' => depth += 1,
                b'}' => depth -= 1,
                _ => {}
            }
            end += 1;
        }
        source.replace_range(
            body..end,
            "{ return json_string_scan(l0_src.ptr, l1_pos, l2_limit, l3_dst->ptr + l4_offset); }",
        );
        source.insert_str(0, "#include <stdint.h>\n#include <stddef.h>\nextern size_t json_string_scan(const uint8_t *, size_t, size_t, uint8_t *);\n");
        fs::write(native.join("main.c"), &source).unwrap();
    }
    fs::write(native.join("bridge.c"), wrapper).unwrap();
    let object = out.join("json_stage2_o3.o");
    run(Command::new("clang")
        .args([
            "-std=c11",
            "-g",
            "-O3",
            "-mcpu=native",
            "-ffp-contract=off",
            "-fPIC",
            "-w",
            "-c",
        ])
        .arg(native.join("bridge.c"))
        .arg("-o")
        .arg(&object));
    let mut objects = vec![object];
    if let Some(path) = leaf {
        objects.push(path);
    }
    archive(out, "json_stage2_o3", &objects);
    let raw = here.join("../bench/raw/stage2-r2/diagnostic-native");
    fs::create_dir_all(&raw).unwrap();
    fs::copy(native.join("main.c"), raw.join("main.c")).unwrap();
    fs::copy(native.join("bridge.c"), raw.join("bridge.c")).unwrap();
    println!(
        "cargo:rerun-if-changed={}",
        package.join("diagnostic.py").display()
    );
    run(Command::new("python3")
        .arg(package.join("diagnostic.py"))
        .arg(raw.join("main.c")));
    let mut diagnostics = Vec::new();
    for (name, source) in [
        ("nocheck", raw.join("bridge.c")),
        ("hand", package.join("hand.c")),
        ("profile", here.join("self_profile.c")),
    ] {
        println!("cargo:rerun-if-changed={}", source.display());
        let object = out.join(format!("stage2_{name}.o"));
        run(Command::new("clang")
            .args([
                "-std=c11",
                "-O3",
                "-g",
                "-mcpu=native",
                "-ffp-contract=off",
                "-fPIC",
                "-w",
                "-c",
                "-DJSON_STAGE2_ENTRY=json_stage2_nocheck",
            ])
            .arg(source)
            .arg("-o")
            .arg(&object));
        diagnostics.push(object);
    }
    let r3 = here.join("../proto/stage2-r3");
    for name in [
        "stage2.h",
        "number.h",
        "string.h",
        "grammar.c",
        "convert.cpp",
        "directed.c",
        "replay.c",
    ] {
        println!("cargo:rerun-if-changed={}", r3.join(name).display());
    }
    let grammar = out.join("stage2_r3.o");
    run(Command::new("clang")
        .args([
            "-std=c11",
            "-O3",
            "-g",
            "-mcpu=native",
            "-mgeneral-regs-only",
            "-ffp-contract=off",
            "-fPIC",
            "-Wall",
            "-Wextra",
            "-c",
        ])
        .arg(r3.join("grammar.c"))
        .arg("-o")
        .arg(&grammar));
    let converter = out.join("stage2_r3_convert.o");
    run(Command::new("clang++")
        .args([
            "-std=c++17",
            "-O3",
            "-g",
            "-mcpu=native",
            "-DNDEBUG",
            "-fPIC",
            "-c",
        ])
        .arg(r3.join("convert.cpp"))
        .arg("-I")
        .arg(out.join("simdjson/singleheader"))
        .arg("-I")
        .arg(out.join("simdjson/include"))
        .arg("-o")
        .arg(&converter));
    let directed = out.join("stage2_r3_directed.o");
    run(Command::new("clang")
        .args(["-std=c11", "-O3", "-mcpu=native", "-c"])
        .arg(r3.join("directed.c"))
        .arg("-o")
        .arg(&directed));
    let traced = out.join("stage2_r3_record.o");
    run(Command::new("clang")
        .args([
            "-std=c11",
            "-O3",
            "-mcpu=native",
            "-mgeneral-regs-only",
            "-fPIC",
            "-c",
            "-DJSON_R3_TRACE",
            "-Djson_stage2_r3=json_stage2_r3_record",
        ])
        .arg(r3.join("grammar.c"))
        .arg("-o")
        .arg(&traced));
    let replay = out.join("stage2_r3_replay.o");
    run(Command::new("clang")
        .args(["-std=c11", "-O3", "-mcpu=native", "-fPIC", "-c"])
        .arg(r3.join("replay.c"))
        .arg("-o")
        .arg(&replay));
    diagnostics.extend([grammar, converter, directed, traced, replay]);
    archive(out, "json_stage2_diagnostics", &diagnostics);
}
