#[test]
fn lo_gate_generated() {
    let mut seed = 0xfedcba9876543210_u64;
    let mut choose = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 32) as usize % n
    };
    let heads = ["cargo test ", "cargo build ", "env X=1 cargo ", "cargo ", "env ",
        "cargo test --no-run ", "cargo build -p x && ", "", "#\n", "cargo\t test "];
    let parts = ["--", " ", "\t", "\n", "\"", "'", "\\", "#", "\r", "--doc", " --no-run",
        "--list", " -h", " --help", " test ", "build", "=x", "Z=2 ", " && ", "--no-run ",
        "cargo ", "test ", " x/y.z", ";", "||", " | ", " & ", " 'q' ", "A=\"b c\" ",
        "λ", "\\\n", "\0", " -- ", "cargo build", "cargo test", "--all", " --test="];
    let regex = lo_paths();
    let paths = ["/", "~/", "file://", "http://", "https://", "\\\\", "://",
        "λ", "C:\\", "~user", "\u{2003}", ";", "`", ">", "\n", " ", "=", ",", "(", ")", "]", ":", "/abc"];
    let mut calls = 0;
    let mut builds = 0;
    let mut prepares = 0;
    let mut invalid = 0;
    for i in 0..1_000_000 {
        let mut input = heads[choose(heads.len())].as_bytes().to_vec();
        for _ in 0..choose(12) {
            input.extend_from_slice(parts[choose(parts.len())].as_bytes());
        }
        if i % 5 == 0 {
            input.push((i / 5) as u8);
        }
        let mut output = vec![0; input.len()*2+16];
        let actual = lo_abi::lo_gate_build(&input,&mut output).unwrap();
        let classify = lo_abi::lo_gate_prepare(&input).unwrap();
        if let Ok(check) = std::str::from_utf8(&input) {
            let expected = build_command(check);
            let got = (actual!=u64::MAX).then(|| &output[..actual as usize]);
            assert_eq!(got,expected.as_deref().map(str::as_bytes),"{i}: {check:?}");
            assert_eq!(classify,prepare_part_only_builds(check),"{i}: {check:?}");
        } else {
            assert_eq!(actual,u64::MAX,"{i}: {input:?}");
            assert!(!classify,"{i}: {input:?}");
            invalid += 1;
        }
        let mut path = String::from_utf8_lossy(&input).into_owned();
        for _ in 0..choose(12) {
            path.push_str(paths[choose(paths.len())]);
        }
        let expected = relative_diagnostic(&path,&regex);
        output.resize(expected.len(),0);
        let n=lo_abi::lo_gate_relative(path.as_bytes(),&mut output).unwrap();
        assert_eq!(n,expected.len() as u64,"{i}: {path:?} -> {expected:?}");
        assert_eq!(output,expected.as_bytes(),"{i}: {path:?}");
        calls += 1;
        builds += usize::from(actual!=u64::MAX);
        prepares += usize::from(classify);
    }
    println!("GATE_GENERATED {}",serde_json::json!({
        "calls_each":calls,"builds":builds,"prepares":prepares,"invalid_utf8":invalid
    }));
}
