mod parts {
    use crate::k;
    include!(concat!(env!("EXACT_ORACLE"), "/adapter/parts.rs"));
}
use crate::k;

fn path(dir: &Path, temp: bool) -> PathBuf {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let mut dst = vec![0; (name.len() + 32).min(u32::MAX as usize)];
    let n = k::host_stage_path(name.as_bytes(), temp, &mut dst).unwrap();
    dir.with_file_name(std::str::from_utf8(&dst[..n as usize]).unwrap())
}

fn drive(op: u32, dir: &Path, name: &str) -> Result<Option<Stage>, String> {
    let file = path(dir, false);
    let own = path(dir, true);
    let mut result = None;
    let mut clock = 0;
    let mut failure = None;
    let mut request = k::host_stage(op, 0, true).unwrap();
    loop {
        let mut ok = true;
        let completion = match request {
            0 => return Ok(result),
            1 => {
                ok = file.exists();
                Ok(())
            }
            2 => match file.parent() {
                Some(p) => fs::create_dir_all(p).map_err(|e| e.to_string()),
                None => Err("stage needs a parent directory".to_owned()),
            },
            3 => {
                let mut fields = parts::Fields::default();
                let name = fields.lend(name);
                let mut dst = [0; 96];
                let n = k::host_stage_json(name.as_bytes(), clock, &mut dst).unwrap();
                assert!(n >= 0);
                fs::write(&own, fields.expand(&dst[..n as usize])).map_err(|e| e.to_string())
            }
            4 => fs::rename(&own, &file).map_err(|e| e.to_string()),
            5 => fs::read(&file).map_err(|e| e.to_string()).and_then(|src| {
                let mut buf = vec![0; src.len()];
                let mut time = [0];
                let n = k::host_stage_read(&src, &mut buf, &mut time).unwrap();
                if n < 0 {
                    let mut dst = vec![0; (src.len() * 6 + 256).min(u32::MAX as usize)];
                    let len = k::host_stage_issue(&src, &mut dst).unwrap();
                    dst.truncate(len as usize);
                    return Err(String::from_utf8(dst).unwrap());
                }
                buf.truncate(n as usize);
                result = Some(Stage {
                    name: String::from_utf8(buf).unwrap(),
                    started_at_ms: time[0],
                });
                Ok(())
            }),
            6 => fs::remove_file(&file).map_err(|e| e.to_string()),
            7 => return Err(failure.unwrap()),
            8 => {
                clock = crate::lease::now_ms();
                Ok(())
            }
            _ => unreachable!(),
        };
        failure = completion.err();
        request = k::host_stage(op, request, ok && failure.is_none()).unwrap();
    }
}
pub fn write(dir: &Path, name: &str) -> Result<(), String> {
    drive(0, dir, name).map(drop)
}
pub fn read(dir: &Path) -> Result<Stage, String> {
    drive(1, dir, "").map(Option::unwrap)
}
pub fn remove(dir: &Path) {
    let _ = drive(2, dir, "");
}
pub fn advance(dir: &Path, name: &str) -> Result<(), String> {
    drive(3, dir, name).map(drop)
}
