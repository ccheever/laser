// Test-only wrapper. Capture the bytes returned by the real ABI, outside
// the adapter. A build that overwrites either file must fail this check.
fn main() {
    use std::{env, path::PathBuf};
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    if let Ok(op) = env::var("DG_REPLACE") {
        let body = fs::read(out.join("reply")).unwrap();
        let status = env::var("DG_STATUS").unwrap().parse().unwrap();
        k::substitute(op.parse().unwrap(), status, &body);
    }
    adapter_build();
    k::check_replies();
    let actual = k::take_calls();
    for op in BUILD_OPS {
        assert_ne!(
            actual & (1u64 << op),
            0,
            "K bypassed in diagnostic build operation {op}"
        );
    }
    // Run a real stock overwrite as a negative control in a disposable directory.
    if let Some(stock) = env::var_os("DG_OVERWRITE") {
        assert!(std::process::Command::new(stock)
            .status()
            .unwrap()
            .success());
    }
    for (op, file) in [
        (26, "ids.rs"),
        (27, "catalog.rs"),
        (41, "applicability.txt"),
    ] {
        let bytes = fs::read(out.join(file)).unwrap();
        assert!(
            k::matches_output(op, &bytes),
            "discarded K output for {file}"
        );
    }
    if let Some(path) = env::var_os("DG_BUILDER") {
        fs::write(path, env::current_exe().unwrap().as_os_str().as_bytes()).unwrap();
    }
}
