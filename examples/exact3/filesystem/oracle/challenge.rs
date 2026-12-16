// Test-only caller. A link wrapper changes the callback path and terminal
// outcome AFTER running K. Reading the directory again gives another answer.
use exact_filesystem::Directory;
use std::fs;

fn main() {
    let path = std::env::temp_dir().join(format!("fs-challenge-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    fs::write(path.join("source"), b"a").unwrap();
    let dir = Directory::root(path.to_str().unwrap(), false).unwrap();
    let result = dir.visit_files("probe/", &mut |name, _, leaf| {
        println!("{name} {leaf}");
        Ok(())
    });
    println!(
        "{}",
        result.err().map(|e| e.raw_os_error().unwrap()).unwrap_or(0)
    );
    fs::remove_dir_all(path).unwrap();
}
