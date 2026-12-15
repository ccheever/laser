mod k {
    include!(concat!(env!("AH_WORK"), "/abi/haptic.rs"));
}
fn run_probe(source: &str, probe: &str, flags: &[&str]) {
    let mut buf = [0; 1024];
    let mut packed = Vec::new();
    for flag in flags {
        packed.extend(flag.bytes());
        packed.push(0);
    }
    let n = k::at_haptics_probe(source.as_bytes(), probe.as_bytes(), &packed, &mut buf).unwrap();
    let args = std::str::from_utf8(&buf[..n as usize])
        .unwrap()
        .split('\0')
        .collect::<Vec<_>>();
    let src = format!("haptics/{source}.swift");
    let file = format!("tool/tests/haptics/{probe}.swift");
    let mut expected = vec!["swiftc", "-parse-as-library", "-warnings-as-errors"];
    expected.extend(flags);
    expected.extend([src.as_str(), file.as_str(), "-o"]);
    assert_eq!(args, expected);
    let bin = std::path::Path::new(env!("AH_WORK")).join(probe);
    let built = Command::new("xcrun").args(args).arg(&bin).output().unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let run = Command::new(bin).output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}
