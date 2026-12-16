use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

pub fn reply(state: &mut [u64; 6], status: u32) -> u32 {
    let (job, seq) = (state[0], state[1]);
    let op = k::lc_captures_reply(state, job, seq, status).unwrap();
    assert_ne!(op, 255);
    op
}
pub fn load_both(corpus: Corpus) -> Result<[Vec<Capture>; 2], String> {
    let [dev, held] = read_files(corpus)?;
    parse_both(
        corpus,
        std::str::from_utf8(&dev).unwrap(),
        std::str::from_utf8(&held).unwrap(),
    )
}
fn read_files(corpus: Corpus) -> Result<[Vec<u8>; 2], String> {
    let mut state = [0; 6];
    let mut op = k::lc_captures_load(1, &mut state).unwrap();
    let mut files = [String::new(), String::new()];
    while op == 5 {
        let i = state[3] as usize;
        let path = crate::captures::path(corpus, Set::BOTH[i]);
        let result = fs::read_to_string(&path);
        op = reply(&mut state, result.is_err() as u32);
        files[i] = result.map_err(|e| format!("read {}: {e}", path.display()))?;
    }
    assert_eq!(op, 8);
    Ok(files.map(String::into_bytes))
}

pub fn atomic_write(path: &Path, contents: &str) -> Result<(), String> {
    let mut state = [0; 6];
    let mut temp = vec![0; path.as_os_str().len() + 16];
    let n = k::lc_captures_temporary(path.as_os_str().as_bytes(), std::process::id(), &mut temp)
        .unwrap();
    let temp = Path::new(std::ffi::OsStr::from_bytes(
        &temp[..usize::try_from(n).unwrap()],
    ));
    let mut op =
        k::lc_captures_atomic_write(1, contents.len().try_into().unwrap(), &mut state).unwrap();
    let mut error = None;
    while op != 13 {
        let result = match op {
            10 => fs::write(temp, contents),
            11 => fs::rename(temp, path),
            12 => fs::remove_file(temp),
            _ => unreachable!(),
        };
        op = reply(&mut state, result.is_err() as u32);
        if error.is_none() {
            error = result.err();
        }
    }
    match error {
        Some(e) => Err(format!("write {}: {e}", path.display())),
        None => Ok(()),
    }
}
