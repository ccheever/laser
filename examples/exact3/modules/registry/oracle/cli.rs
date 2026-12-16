use std::process::Command;

fn main() {
    let executable = std::env::args_os().nth(1).unwrap();
    let dir = std::env::temp_dir().join(format!("exact-export-destination-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let manifest = dir.join("app.json");
    std::fs::write(&manifest, "keep manifest").unwrap();
    for count in [1, 2, 7] {
        let result = Command::new(&executable)
            .args(vec![&dir; count])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1));
        assert!(result.stdout.is_empty());
        assert_eq!(std::fs::read(&manifest).unwrap(), b"keep manifest");
        println!(
            "{} {:?}",
            count + 1,
            String::from_utf8(result.stderr).unwrap()
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}
