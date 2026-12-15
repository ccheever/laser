// Replay the original entry point with injectable I/O. Each invocation
// records its operation, completion status and actual path argument.
use std::io::Write;
use std::path::PathBuf;

#[derive(Debug)]
struct Injected;
fn event(op: u8, failed: bool, name: &str) {
    let mut out = std::io::stdout().lock();
    out.write_all(&[op, failed as u8, name.len() as u8])
        .unwrap();
    out.write_all(name.as_bytes()).unwrap();
}
fn perform(op: u8, name: &str) -> Result<(), Injected> {
    let failed = op == std::env::args().nth(1).unwrap().parse::<u8>().unwrap();
    event(op, failed, name);
    if failed {
        Err(Injected)
    } else {
        Ok(())
    }
}
mod reference {
    use super::*;
    const LOCAL_SCHEMA_PATH: &str = "../tables/schema.json";
    macro_rules! println {
        ($($part:tt)*) => {{
            let line=format!($($part)*);
            event(1,false,line.strip_prefix("cargo:rerun-if-changed=").unwrap());
        }};
    }
    mod fs {
        use super::*;
        pub fn read_to_string(path: &str) -> Result<String, Injected> {
            perform(2, path)?;
            Ok("{}".to_owned())
        }
        pub fn write(path: &PathBuf, _: String) -> Result<(), Injected> {
            perform(5, path.strip_prefix("root").unwrap().to_str().unwrap())
        }
    }
    mod env {
        use super::*;
        pub fn var(key: &str) -> Result<String, Injected> {
            perform(4, key)?;
            Ok("root".to_owned())
        }
    }
    struct Schema;
    mod serde_json {
        use super::*;
        pub fn from_str(_: &str) -> Result<Schema, Injected> {
            perform(3, "")?;
            Ok(Schema)
        }
    }
    fn generate(_: &Schema) -> String {
        String::new()
    }
    include!("entry.inc");
    pub fn entry() {
        main();
    }
}
fn main() {
    if std::env::args().nth(1).is_some() {
        std::panic::set_hook(Box::new(|info| {
            if let Some(msg) = info.payload().downcast_ref::<String>() {
                if let Some(path) = msg.strip_suffix(": Injected") {
                    event(7, false, path);
                    std::io::stdout().flush().unwrap();
                    std::process::exit(86);
                }
            }
        }));
        reference::entry();
        event(6, false, "");
        return;
    }
    for failure in [0, 2, 3, 4, 5] {
        let run = std::process::Command::new(std::env::current_exe().unwrap())
            .arg(failure.to_string())
            .output()
            .unwrap();
        assert_eq!(run.status.code(), Some(if failure == 0 { 0 } else { 86 }));
        assert!(run.stderr.is_empty());
        print!("host ");
        for b in run.stdout {
            print!("{b:02x}");
        }
        println!();
    }
}
