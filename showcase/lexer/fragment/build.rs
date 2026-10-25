// @ref LLP 0002.003#36-benchmark-discipline — one emitted source, identical flags except optimization
use std::{env, fs, path::Path, process::Command};

fn run(command: &mut Command, log: &mut String) {
    log.push_str(&format!("{command:?}\n"));
    let output = command.output().expect("launch build tool");
    assert!(
        output.status.success(),
        "{command:?}\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn field_type(source: &str, name: &str, field: &str) -> String {
    let body = source
        .split(&format!("struct {name} {{\n"))
        .nth(1)
        .expect("emitted struct")
        .split("};")
        .next()
        .unwrap();
    body.lines()
        .find_map(|line| {
            let line = line.trim().strip_suffix(';')?;
            let (ty, actual) = line.rsplit_once(' ')?;
            (actual.trim_start_matches('*') == field).then(|| ty.trim_end_matches('*').to_owned())
        })
        .expect("emitted field")
}

fn main() {
    let here = env::current_dir().unwrap();
    let root = here.join("../../..").canonicalize().unwrap();
    let out = env::var_os("OUT_DIR").unwrap();
    let out = Path::new(&out);
    let cli = env::var_os("LASER_CLI")
        .map(Into::into)
        .unwrap_or_else(|| root.join("target/debug/laser"));
    assert!(
        cli.is_file(),
        "build the CLI first: cargo build -p laser-cli (or set LASER_CLI)"
    );
    let mut log = String::new();
    // @ref LLP 0002.003#4-sequence-gates-and-cost — package builds also check the complete fragment closure.
    let snapshot = out.join("fragment-ir");
    if snapshot.exists() {
        fs::remove_dir_all(&snapshot).unwrap();
    }
    run(
        Command::new(&cli)
            .arg("fragment")
            .arg(&here)
            .args(["--entry", "lex_spans", "--contract", "lexer-v1", "-o"])
            .arg(&snapshot),
        &mut log,
    );
    run(
        Command::new(&cli)
            .arg("build")
            .arg(here.clone())
            .args(["--target", "native", "--emitter", "c", "--out"])
            .arg(out),
        &mut log,
    );
    let source = fs::read_to_string(out.join("main.c")).unwrap();
    let signature = source
        .lines()
        .find(|line| line.starts_with("static ") && line.contains(" f_lex_spans("))
        .expect("reachable lex_spans");
    let (ret, params) = signature
        .strip_prefix("static ")
        .unwrap()
        .split_once(" f_lex_spans(")
        .unwrap();
    let params: Vec<&str> = params
        .trim_end_matches(';')
        .trim_end_matches(')')
        .split(", ")
        .collect();
    assert_eq!(params.len(), 7);
    let ty = |i: usize| params[i].split_whitespace().next().unwrap().to_owned();
    let token_list = ty(2);
    let refusal_list = ty(4);
    let level_list = ty(5);
    let replacements = [
        ("@VIEW@", ty(0)),
        ("@OUT@", ret.to_owned()),
        ("@TOKEN@", field_type(&source, &token_list, "ptr")),
        ("@REFUSAL@", field_type(&source, &refusal_list, "ptr")),
        ("@LEVEL@", field_type(&source, &level_list, "ptr")),
        ("@TOKEN_LIST@", token_list),
        ("@REFUSAL_LIST@", refusal_list),
        ("@LEVEL_LIST@", level_list),
    ];
    let mut bridge = fs::read_to_string(here.join("bridge.c.in")).unwrap();
    for (from, to) in replacements {
        bridge = bridge.replace(from, &to);
    }
    for opt in ["O3"] {
        let translation_unit = out.join(format!("bridge-{opt}.c"));
        fs::write(
            &translation_unit,
            bridge
                .replace("ARM_LEX", &format!("fragment_c_{opt}"))
                .replace("ARM_NUMBER", &format!("fragment_c_number_{opt}")),
        )
        .unwrap();
        let object = out.join(format!("fragment-c-{opt}.o"));
        run(
            Command::new("clang")
                .args([
                    "-std=c11",
                    &format!("-{opt}"),
                    "-ffp-contract=off",
                    "-mcpu=native",
                    "-g",
                    "-w",
                    "-fno-strict-aliasing",
                    "-DLSR_COUNT_ALLOC",
                ])
                .arg("-c")
                .arg(&translation_unit)
                .arg("-o")
                .arg(&object),
            &mut log,
        );
        let archive = out.join(format!("libfragment_c_{opt}.a"));
        run(
            Command::new("ar").arg("crs").arg(&archive).arg(&object),
            &mut log,
        );
        println!("cargo:rustc-link-lib=static=fragment_c_{opt}");
    }
    fs::write(out.join("commands.txt"), log).unwrap();
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=m");
    println!("cargo:rerun-if-env-changed=LASER_CLI");
    println!("cargo:rerun-if-changed={}", cli.display());
    println!("cargo:rerun-if-changed=bridge.c.in");
    for entry in fs::read_dir(here.clone()).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "lsr") {
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
    // [observed] The emitted main embeds runtime headers from crates/laser-native/src.
    println!(
        "cargo:rerun-if-changed={}",
        root.join("crates/laser-native/src").display()
    );
}
