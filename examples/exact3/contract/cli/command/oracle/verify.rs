// Use the unmodified binary for parsing, diagnostics and exit codes.
// As its fake Cargo, echo the raw cwd and argv instead of invoking Lean.
use std::{env,fs,path::Path,process::{Command,ExitCode}};
use std::io::Write;
use std::os::unix::ffi::OsStrExt;

fn main() -> ExitCode {
    let mut args=env::args();
    if args.nth(1).as_deref()==Some("run") {
        let mut stdout=std::io::stdout();
        for s in std::iter::once(env::current_dir().unwrap().into_os_string()).chain(env::args_os()) {
            stdout.write_all(s.as_bytes()).unwrap();
            stdout.write_all(&[0]).unwrap();
        }
        return ExitCode::from(env::var("CHILD_STATUS").unwrap().parse::<u8>().unwrap());
    }
    let bin = env::args().nth(1).unwrap();
    let me = env::current_exe().unwrap();
    let dir = env::current_dir().unwrap().join("verify-root");
    fs::create_dir_all(dir.join("contract/cli")).unwrap();
    fs::create_dir_all(dir.join("semantics")).unwrap();
    fs::write(dir.join("contract/cli/Cargo.toml"),"").unwrap();
    fs::write(dir.join("a"),"").unwrap();
    let marker=dir.join("semantics/lakefile.toml");
    let cases: Vec<(Vec<String>,i32)> = serde_json::from_str(include_str!("verify.json")).unwrap();
    for (argv,status) in cases {
        fs::write(&marker,"").unwrap();
        if status==-2 {fs::remove_file(&marker).unwrap();}
        let program=if status==-1 { Path::new("./missing-cargo") } else { &me };
        let output=Command::new(&bin).arg("verify").args(&argv).current_dir(&dir)
            .env("EXACT_ROOT",&dir).env("CARGO",program)
            .env("CHILD_STATUS",status.to_string()).output().unwrap();
        let clean=|bytes: Vec<u8>| String::from_utf8(bytes).unwrap()
            .replace(dir.to_str().unwrap(),"/sdk")
            .replace(me.to_str().unwrap(),"mycargo");
        let out=clean(output.stdout);
        let err=clean(output.stderr);
        println!("{}",serde_json::json!([argv,status,output.status.code(),out,err]));
    }
    ExitCode::SUCCESS
}
