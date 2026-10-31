// @ref LLP 0002.003#36-benchmark-discipline — pinned incumbent and the same emitted C at O3/O0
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
fn main() {
    let here = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../proto/decode.s");
    let words = out.join("decode-words.o");
    run(Command::new("clang")
        .args(["-c", "-g"])
        .arg(here.join("../proto/decode.s"))
        .arg("-o")
        .arg(&words));
    archive(&out, "decomp_words", &[words]);
    let tar = here.join("../bench/raw/supplied/lz4-1.10.0.tar.gz");
    println!("cargo:rerun-if-changed={}", tar.display());
    let hash = run(Command::new("shasum").args(["-a", "256"]).arg(&tar));
    assert_eq!(
        hash.split_whitespace().next().unwrap(),
        "537512904744b35e232912055ccf8ec66d768639ff3abe5788d90d792ec5f48b"
    );
    let upstream = out.join("lz4");
    fs::create_dir_all(&upstream).unwrap();
    run(Command::new("tar")
        .arg("-xzf")
        .arg(&tar)
        .arg("-C")
        .arg(&upstream)
        .arg("--strip-components=1"));
    let vendor = upstream.join("lib");
    let mut objects = vec![];
    for name in ["lz4", "lz4hc"] {
        let object = out.join(format!("{name}.o"));
        run(Command::new("clang")
            .args([
                "-std=c11",
                "-O3",
                "-mcpu=native",
                "-DNDEBUG",
                "-g",
                "-fPIC",
                "-c",
            ])
            .arg(vendor.join(format!("{name}.c")))
            .arg("-o")
            .arg(&object));
        objects.push(object);
    }
    archive(&out, "decomp_lz4", &objects);
    println!("cargo:rerun-if-changed=../bench/profile-gen.py");
    run(Command::new("python3")
        .arg(here.join("../bench/profile-gen.py"))
        .arg(&vendor)
        .arg(&objects[0])
        .arg(&out));
    let mut profiles: Vec<_> = (0..8).map(|m| out.join(format!("profile-{m}.o"))).collect();
    profiles.push(out.join("profile-exact.o"));
    archive(&out, "decomp_profiles", &profiles);
    println!("cargo:rerun-if-changed=generate.c");
    let generator = out.join("lz4-generate");
    run(Command::new("clang")
        .args(["-std=c11", "-O3", "-mcpu=native", "-DNDEBUG"])
        .arg(here.join("generate.c"))
        .args(&objects)
        .arg("-I")
        .arg(&vendor)
        .arg("-o")
        .arg(&generator));
    let raw_build = here.join("../bench/raw/build");
    fs::create_dir_all(&raw_build).unwrap();
    fs::copy(&generator, raw_build.join("lz4-generate")).unwrap();
    fs::write(raw_build.join("upstream.txt"), vendor.display().to_string()).unwrap();
    let package = here.join("../arm-c");
    for name in ["main.lsr", "decode.lsr", "package.json", "bridge.c.in"] {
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
        .find(|s| s.starts_with("static ") && s.contains(" f_decomp("))
        .expect("Laser entry ABI");
    let (ret, params) = signature
        .strip_prefix("static ")
        .unwrap()
        .split_once(" f_decomp(")
        .unwrap();
    let params: Vec<_> = params
        .trim_end_matches(';')
        .trim_end_matches(')')
        .split(", ")
        .collect();
    assert_eq!(params.len(), 4);
    let ty = |i: usize| {
        params[i]
            .split_whitespace()
            .next()
            .unwrap()
            .trim_end_matches('*')
            .to_owned()
    };
    let wrapper = fs::read_to_string(package.join("bridge.c.in"))
        .unwrap()
        .replace("@VIEW@", &ty(0))
        .replace("@LIST@", &ty(2))
        .replace("@OUT@", ret);
    fs::write(native.join("bridge.c"), wrapper).unwrap();
    for level in ["3", "0"] {
        let name = format!("decomp_laser_o{level}");
        let object = out.join(format!("{name}.o"));
        run(Command::new("clang")
            .args([
                "-std=c11",
                &format!("-O{level}"),
                "-mcpu=native",
                "-fPIC",
                "-g",
                "-w",
                "-c",
            ])
            .arg(format!("-DDECOMP_ENTRY={name}"))
            .arg(native.join("bridge.c"))
            .arg("-o")
            .arg(&object));
        archive(&out, &name, &[object]);
    }
    fs::copy(native.join("main.c"), raw_build.join("laser.c")).unwrap();
    let flags = "LZ4 1.10.0: clang -std=c11 -O3 -mcpu=native -DNDEBUG -g -fPIC\nLaser: clang -std=c11 -O3|-O0 -mcpu=native -g -fPIC (identical C)\nRust: cargo --release; recommended RUSTFLAGS=-C target-cpu=native\n";
    fs::write(raw_build.join("flags.txt"), flags).unwrap();
    println!("cargo:rustc-env=DECOMP_FLAGS={}", flags.replace('\n', "; "));
}
