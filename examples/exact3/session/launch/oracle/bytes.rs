// Pin private hashing from the workspace and use Unix's actual SystemTime Debug.
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};
include!("private_bodies.rs");
mod k {
    include!("session.rs");
}

fn main() {
    let mut state = 873u64;
    let mut word = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state >> 32
    };
    let mut bytes = Vec::with_capacity(4096);
    let mut dots = 0;
    let mut lower = 0;
    let mut runs = 0;
    for i in 0..std::env::args().nth(1).unwrap().parse::<u32>().unwrap() {
        bytes.clear();
        let n = if i % 16384 == 0 {
            4096
        } else {
            (word() % 71) as usize
        };
        bytes.extend((0..n).map(|_| word() as u8));
        if i < 256 {
            bytes = vec![i as u8];
        } else if i % 13 == 0 {
            bytes.clear();
            bytes.extend_from_slice(if i % 2 == 0 {
                b".exact"
            } else {
                b"lower-collection-port"
            });
            match i % 5 {
                0 => bytes.push(0),
                1 => {
                    bytes.pop();
                }
                2 => {
                    bytes[1] ^= 1;
                }
                _ => {}
            }
        }
        let path = Path::new(std::ffi::OsStr::from_bytes(&bytes));
        let directory = word() & 1 == 1;
        let expected = if !directory {
            2
        } else if path.ends_with(".exact") {
            0
        } else {
            1
        };
        // A directory entry is one base name, never a multi-component path.
        let file = path.file_name().unwrap_or_default().as_encoded_bytes();
        assert_eq!(
            k::ses_launch_copy(directory, file).unwrap(),
            expected,
            "{i} {bytes:?}"
        );
        dots += u32::from(expected == 0);
        let status = if bytes == b"lower-collection-port" {
            2
        } else {
            1
        };
        assert_eq!(
            k::ses_launch_compile_status(&bytes).unwrap(),
            status,
            "{i} {bytes:?}"
        );
        lower += u32::from(status == 2);
        let seed = match i % 3 {
            0 => 0,
            1 => u64::MAX,
            _ => (word() << 32) | word(),
        };
        let start = word() as usize % (bytes.len() + 1);
        let hash = digest(seed, &bytes);
        assert_eq!(
            k::ses_launch_digest(seed, &bytes).unwrap(),
            hash,
            "{i} {bytes:?}"
        );
        let h = k::ses_launch_digest(seed, &bytes[..start]).unwrap();
        assert_eq!(
            k::ses_launch_extend(h, &bytes[start..]).unwrap(),
            hash,
            "{i} {bytes:?}"
        );
        assert_eq!(
            k::ses_launch_identity(&bytes).unwrap(),
            identity(path),
            "{i} {bytes:?}"
        );
        let pid = word() as u32;
        let d = Duration::new(word(), (word() % 1_000_000_000) as u32);
        let negative = i % 2 == 1;
        let now = if negative {
            UNIX_EPOCH - d
        } else {
            UNIX_EPOCH + d
        };
        let stamp = format!("{:?}", (pid, now));
        let dir = digest(0, &bytes);
        let session = (digest(dir, stamp.as_bytes()) >> 1) | 1;
        assert_eq!(
            k::ses_launch_session_identity(&bytes, stamp.as_bytes()).unwrap(),
            session,
            "{i} {bytes:?}"
        );
        assert_eq!(
            k::ses_launch_mint(dir, pid, negative, d.as_secs(), d.subsec_nanos()).unwrap(),
            session,
            "{i} {bytes:?} {stamp}"
        );
        let mut buffer = [0; 21];
        let n = k::ses_launch_extension(pid, d.subsec_nanos(), &mut buffer).unwrap();
        assert_eq!(
            &buffer[..n as usize],
            format!("{pid}.{}", d.subsec_nanos()).as_bytes(),
            "{i}"
        );
        runs += 1;
    }
    println!("{runs} {dots} {lower}");
}
