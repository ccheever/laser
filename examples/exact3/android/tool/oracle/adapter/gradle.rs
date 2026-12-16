use crate::{ffi, Result};
use std::{
    ffi::OsStr,
    fs,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
    process::Command,
};

fn text(id: u32) -> String {
    let mut dst = vec![0; 128];
    loop {
        let n = ffi::at_gradle_text(id, &mut dst).unwrap();
        if n == -1 {
            let next = (dst.len() * 2).min(u32::MAX as usize);
            assert!(next > dst.len(), "K output exceeds the u32 slice limit");
            dst.resize(next, 0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap();
    }
}

pub(super) fn resolve(sdk: &Path, inputs: &[PathBuf], scratch: &Path) -> Result<()> {
    let root = scratch.join(text(0));
    let init = scratch.join(text(5));
    let count = inputs
        .len()
        .try_into()
        .map_err(|_| "too many Android SDK inputs")?;
    let mut state = ffi::at_gradle_step(count, 0, 1).unwrap();
    let mut to = PathBuf::new();
    let mut err = None;
    let mut output = None;
    loop {
        let op = state as u32;
        let i = (state >> 32) as usize;
        let mut io = |r: std::io::Result<()>| {
            err = r.err();
            u32::from(err.is_none())
        };
        let completion = match op {
            0 => return Ok(()),
            20 => {
                let p = inputs[i].as_os_str().as_bytes();
                let span = ffi::at_gradle_relative(sdk.as_os_str().as_bytes(), p).unwrap();
                let (a, b) = ((span >> 32) as usize, span as u32 as usize);
                if a > b {
                    2
                } else {
                    to = root.join(OsStr::from_bytes(&p[a..b]));
                    1
                }
            }
            21 => match to.parent() {
                Some(dir) => io(fs::create_dir_all(dir)),
                None => 2,
            },
            22 => io(fs::copy(&inputs[i], &to).map(|_| ())),
            23 => return Err(format!("{}: {}", inputs[i].display(), err.unwrap())),
            24 => return Err(text(14)),
            1..=4 => root.join(text(op)).is_file().into(),
            5 => io(fs::write(&init, text(7))),
            6 => {
                let argv = text(8);
                let mut args = argv.split('\0');
                let mut command = Command::new(args.next().unwrap());
                let goal = args.next_back().unwrap();
                match command
                    .args(args)
                    .arg(&init)
                    .arg(goal)
                    .current_dir(&root)
                    .output()
                {
                    Ok(o) => {
                        let ok = o.status.success();
                        output = Some(o);
                        ok.into()
                    }
                    Err(e) => {
                        err = Some(e);
                        2
                    }
                }
            }
            7 => scratch.join(text(6)).is_file().into(),
            11 | 12 => return Err(text(9).replace("{}", &text(op - 10))),
            14 => return Err(text(10)),
            15 => return Err(err.unwrap().to_string()),
            16 => {
                let o = output.unwrap();
                return Err(format!(
                    "{}{}{}",
                    text(12),
                    String::from_utf8_lossy(&o.stdout),
                    String::from_utf8_lossy(&o.stderr)
                ));
            }
            17 => return Err(text(11)),
            19 => return Err(format!("{}{}", text(13), err.unwrap())),
            _ => unreachable!(),
        };
        state = ffi::at_gradle_step(count, state, completion).unwrap();
    }
}
