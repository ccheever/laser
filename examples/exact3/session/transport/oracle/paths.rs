use exact_session::{default_dir, id, socket};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

fn main() {
    // The existing filesystem root has a stable canonical spelling.
    let root = Path::new("/");
    println!(
        "{} {}",
        id(root).unwrap(),
        default_dir(root).unwrap().display()
    );
    let mut state = 0xbaddad_u64;
    let mut inputs = vec![
        vec![],
        b"s".to_vec(),
        b"app/.exact/proxy".to_vec(),
        b"s/../s".to_vec(),
        vec![b'd'; 204],
        vec![255, 0, 254],
    ];
    for n in 1..=24 {
        let mut path = vec![0];
        for _ in 0..n {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            path.push((state >> 40) as u8);
        }
        inputs.push(path);
    }
    for raw in inputs {
        let result = socket(Path::new(OsStr::from_bytes(&raw)));
        let name = result.file_name().unwrap().to_str().unwrap();
        println!(
            "{} {name}",
            raw.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
}
