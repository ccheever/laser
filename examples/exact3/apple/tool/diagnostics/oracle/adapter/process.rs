use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt, OsStringExt};

pub fn root() -> PathBuf {
    let dir = env!("CARGO_MANIFEST_DIR").as_bytes();
    let mut p = vec![0; dir.len() + 8];
    let n = diag_k::at_root(dir, &mut p).unwrap();
    p.truncate(n as usize);
    let mut job = DiagEffects::open(1, 0);
    assert_eq!(job.op(), 20);
    let result = PathBuf::from(OsString::from_vec(p)).canonicalize();
    job.complete(
        0,
        result
            .as_ref()
            .err()
            .map_or(0, |e| e.raw_os_error().unwrap_or(-1) as u64),
        0,
    );
    result.expect("workspace exists")
}

fn tool_command(program: impl AsRef<OsStr>) -> Command {
    raise_open_file_limit();
    Command::new(program)
}

fn begin_command() -> [u64; 17] {
    let mut job = [0; 17];
    job[0] = 1;
    assert_eq!(
        diag_k::at_command_step(&mut job, &[], cfg!(target_os = "macos")).unwrap(),
        0
    );
    #[cfg(target_os = "macos")]
    {
        let mut limit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        while job[3] == 27 {
            let mut done = [0; 8];
            done[..4].copy_from_slice(&job[9..13]);
            let rc = if job[16] == 1 {
                unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) }
            } else {
                limit.rlim_cur = job[15];
                unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &limit) }
            };
            done[4] = limit.rlim_cur;
            done[5] = rc as u64;
            done[7] = limit.rlim_max;
            assert_eq!(diag_k::at_command_step(&mut job, &done, true).unwrap(), 0);
        }
    }
    assert_eq!(job[3], 21);
    job
}
pub(crate) fn raise_open_file_limit() {
    begin_command();
}

fn lossy(bytes: &[u8]) -> String {
    let mut v = vec![0; bytes.len() * 3];
    let n = diag_k::at_lossy(bytes, &mut v).unwrap();
    v.truncate(n as usize);
    String::from_utf8(v).unwrap()
}
fn invoke(program: &str, args: &[String], mode: u32) -> Result<String> {
    let mut job = begin_command();
    let mut done = [0; 8];
    done[..4].copy_from_slice(&job[9..13]);
    let output = Command::new(program)
        .args(args)
        .current_dir(root())
        .output();
    let capture = match output {
        Ok(o) => (
            o.status.to_string(),
            lossy(&o.stdout),
            lossy(&o.stderr),
            None,
            o.status.success(),
        ),
        Err(e) => {
            done[5] = e.raw_os_error().unwrap_or(-1) as u64;
            (
                String::new(),
                String::new(),
                String::new(),
                Some(e.to_string()),
                false,
            )
        }
    };
    assert_eq!(
        diag_k::at_command_step(&mut job, &done, cfg!(target_os = "macos")).unwrap(),
        0
    );
    assert_eq!(job[8], 1);
    let (status, out, err, failed, ok) = capture;
    let mut w = Loan::tuple(7);
    w.string(program);
    w.strings(args);
    w.string(&status);
    w.string(&out);
    w.string(&err);
    w.option(failed.as_ref(), |w, s| w.string(s));
    w.row(1, ok as u64);
    let reply = w.call(mode);
    let rank = reply[0].as_u64().unwrap();
    let message = word(&reply[1]);
    match rank {
        0 => Ok(message),
        3 => Err(Failure::Environment(message)),
        4 => Err(Failure::Internal(message)),
        _ => unreachable!(),
    }
}

pub fn run(program: &str, args: &[String]) -> Result<String> {
    invoke(program, args, 40)
}
pub fn sdk_tool(program: &str, args: &[String]) -> Result<String> {
    invoke(program, args, 41)
}
pub fn terminate(pid: i32) -> Result<()> {
    let mut w = Loan::tuple(1);
    w.row(3, pid as u64);
    let reply = w.call(43);
    let program = word(&reply[0]);
    let mut args = list(&reply[1], word);
    // The two original process-refusal cases may only probe the kernel.
    // Signal zero checks permission and existence without sending TERM.
    if std::env::var_os("DIAG_PROBE_ONLY").is_some() {
        assert_eq!(args, ["-TERM".to_owned(), pid.to_string()]);
        args[0] = "-0".into();
    }
    invoke(&program, &args, 42).map(drop)
}
pub fn strings(args: &[&str]) -> Vec<String> {
    let mut w = Loan::tuple(1);
    w.array(args, |w, s| w.string(s));
    list(&w.call(44), word)
}
pub fn swift_module_cache(out: &Path) -> PathBuf {
    let dir = out.as_os_str().as_bytes();
    let value = DiagEffects::once(2, 24, || std::env::var_os("EXACT_HOURLY_SWIFT_CACHE"));
    let raw = value.as_deref().unwrap_or_default().as_bytes();
    let mut v = vec![0; dir.len() + raw.len() + 16];
    let n = diag_k::at_swift_module_cache(dir, raw, value.is_some(), &mut v).unwrap();
    v.truncate(n as usize);
    PathBuf::from(OsString::from_vec(v))
}
pub fn run_swift(args: &[String], out: &Path) -> Result<String> {
    let cache = swift_module_cache(out);
    let mut w = Loan::tuple(2);
    w.strings(args);
    w.string(&lossy(cache.as_os_str().as_bytes()));
    let argv = list(&w.call(45), word);
    run("xcrun", &argv)
}
fn artifact_credit(size: u64) -> Result<()> {
    let mut message = [0; 64];
    match diag_k::at_artifact_credit(size, &mut message) {
        Ok(1) => Ok(()),
        Ok(n) if (2..=64).contains(&n) => Err(Failure::Internal(
            String::from_utf8(message[..n as usize].to_vec()).unwrap(),
        )),
        _ => Err(Failure::Internal("invalid artifact credit".into())),
    }
}
pub fn artifact(path: &Path) -> Result<Artifact> {
    let raw = path.as_os_str().as_bytes();
    let mut job = DiagEffects::open(3, 0);
    assert_eq!(job.op(), 8);
    if let Ok(stat) = fs::metadata(path) {
        if let Err(e) = artifact_credit(stat.len()) {
            job.complete(0, 1, stat.len());
            return Err(e);
        }
    }
    let data = fs::read(path);
    job.complete(
        0,
        data.as_ref()
            .err()
            .map_or(0, |e| e.raw_os_error().unwrap_or(-1) as u64),
        data.as_ref().map_or(0, |v| v.len() as u64),
    );
    if job.error() != 0 {
        return Err(diag_text(68, lossy(raw), data.unwrap_err().to_string()).into());
    }
    let data = data.unwrap();
    artifact_credit(data.len() as u64)?;
    let mut size = [0u64];
    let mut d = vec![0; raw.len() * 3];
    let mut revision = [0; 71];
    let n = diag_k::at_artifact(
        root().as_os_str().as_bytes(),
        raw,
        &data,
        &mut d,
        &mut revision,
        &mut size,
    )
    .map_err(|_| Failure::Internal("artifact loan refused".into()))?;
    d.truncate(n as usize);
    Ok(Artifact {
        path: String::from_utf8(d).unwrap(),
        bytes: size[0],
        revision: String::from_utf8(revision.to_vec()).unwrap(),
    })
}
