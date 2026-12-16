// A process double for the oracle only. Record argv before performing the
// requested fixture operation. No tool or network is invoked from here.
use std::{env, fs, io::Write, path::Path};
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let mut log = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open("trace")
        .unwrap();
    writeln!(log, "{}", args.join("\0")).unwrap();
    let mode = fs::read_to_string("mode").unwrap();
    if mode == "blank" && args[0] == "nm" {
        eprintln!("   ");
        std::process::exit(1)
    }
    if mode == args[0]
        || (mode == "prelink" && matches!(args[0].as_str(), "llvm-nm" | "nm"))
        || (args[0] == "run" && args[9] == mode)
    {
        eprintln!("tool refused");
        std::process::exit(1)
    }
    match args[0].as_str() {
        "run" => {
            let start = args.iter().position(|a| a == "--").unwrap() + 1;
            if (mode == "no-assets" && args[start] == "--bake-assets")
                || (mode == "no-shader" && args[start] == "--verify")
            {
                let path = if mode == "no-assets" {
                    &args[start + 1]
                } else {
                    &args[start + 2]
                };
                let _ = fs::remove_file(path);
                return;
            }
            match args[start].as_str() {
                "--bake-assets" => fs::write(&args[start + 1], b"EXASBND1\x01abcd").unwrap(),
                "--contract" => fs::write(&args[start + 2], b"EXGSKEY1__@vertex").unwrap(),
                "--verify" => assert!(Path::new(&args[start + 2]).is_file()),
                _ => unreachable!(),
            }
        }
        "build" => {
            fs::write("flags", env::var("CARGO_ENCODED_RUSTFLAGS").unwrap()).unwrap();
            fs::write("subdir", env::var("CARGO_TARGET_DIR").unwrap()).unwrap();
            print!("{}", fs::read_to_string("stdout").unwrap());
        }
        "llvm-nm" => println!("0 T safe"),
        "nm" if args[1] == "-U" => println!("0 T safe"),
        "nm" => print!("{}", fs::read_to_string("exports").unwrap()),
        "--sdk" => println!("  27.2  "),
        "ld" if mode == "no-object" => {
            let _ = fs::remove_file(args.last().unwrap());
        }
        "ld" => fs::write(args.last().unwrap(), b"ordinary EXGSKEY1__@vertex data").unwrap(),
        _ => unreachable!(),
    }
}
