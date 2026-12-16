mod inventory;
use std::fs;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

fn list(path: &Path) -> io::Result<Vec<u8>> {
    let mut entries = vec![];
    for entry in fs::read_dir(path)? {
        let child = entry?.path();
        entries.push(child.is_dir() as u8);
        entries.extend_from_slice(child.as_os_str().as_bytes());
        entries.push(0);
    }
    Ok(entries)
}

fn main() {
    let mut s = [0u64; 40];
    let mut r = [0u64; 6];
    let mut b = vec![];
    let mut action = 0;
    loop {
        let op = inventory::lo_inventory_step(action, 5, &[], &mut s, &mut b, &r).unwrap();
        if op == 0 {
            break;
        }
        action = 1;
        r = [s[1], 0, 0, s[2], s[3], 0];
        let path = Path::new(std::ffi::OsStr::from_bytes(
            &b[s[7] as usize..(s[7] + s[8]) as usize],
        ));
        let result = match op {
            1 => {
                b.resize(s[6] as usize, 0);
                continue;
            }
            7 => list(path),
            3 => fs::read(path),
            _ => panic!("op {op}"),
        };
        let data = result.unwrap_or_else(|e| {
            r[2] = 1;
            e.to_string().into_bytes()
        });
        let start = s[9] as usize;
        r[5] = u64::try_from(data.len()).unwrap();
        assert!(r[5] <= s[10]);
        b.resize(b.len().max(start + data.len()), 0);
        b[start..start + data.len()].copy_from_slice(&data);
    }
    let result = &b[s[9] as usize..(s[9] + s[10]) as usize];
    assert_eq!(s[11], 0, "{}", String::from_utf8_lossy(result));
    io::stdout().write_all(result).unwrap();
}
