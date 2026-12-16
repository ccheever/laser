// Compare the two staging implementations with actual Unix descriptors.
// Each row gets a new private origin. Only the random stage name differs.
use super::{error, refusal, Result};
use std::{
    fs::{self, File},
    os::unix::fs::{symlink, PermissionsExt},
    path::Path,
};
mod stock {
    include!("live_original.rs");
}
mod port {
    include!("origin_driver.rs");
}
fn io(e: impl ToString) -> exact_toolchain::Refusal {
    refusal("toolchain.io", e)
}
fn inspect(root: &Path) -> Vec<(String, u32, Vec<u8>)> {
    let mut result = Vec::new();
    for item in fs::read_dir(root).unwrap() {
        let path = item.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        assert!(!name.starts_with(".publish-"), "stage leaked");
        let meta = fs::symlink_metadata(&path).unwrap();
        let contents = if meta.is_dir() {
            vec![]
        } else if meta.is_symlink() {
            fs::read_link(&path)
                .unwrap()
                .to_string_lossy()
                .as_bytes()
                .to_vec()
        } else {
            fs::read(&path).unwrap()
        };
        result.push((name, meta.permissions().mode(), contents));
    }
    result.sort();
    result
}
macro_rules! exercise {
    ($m:ident,$case:expr) => {{
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let root = File::open(dir).unwrap();
        let name = Path::new("head.json");
        let head = dir.join(name);
        fs::write(dir.join("other"), b"unchanged").unwrap();
        let run = || -> Result<String> {
            match $case {
                0..=3 => {
                    match $case {
                        1 => fs::write(&head, b"abc").unwrap(),
                        2 => symlink("other", &head).unwrap(),
                        3 => fs::create_dir(&head).unwrap(),
                        _ => {}
                    }
                    return Ok(match $m::look(&root, name)? {
                        $m::Held::Nothing => "absent".into(),
                        $m::Held::File(len) => format!("file-{len}"),
                        $m::Held::Other => "other".into(),
                    });
                }
                4..=6 => {
                    if $case == 5 {
                        fs::create_dir(dir.join("commits")).unwrap();
                    }
                    if $case == 6 {
                        symlink("other", dir.join("commits")).unwrap();
                    }
                    let _dir = $m::create_commits(&root)?;
                }
                7 => drop($m::Staged::new(&root, b"discard")?),
                8 => {
                    $m::Staged::new(&root, &[])?.replace(name)?;
                }
                9 => {
                    $m::Staged::new(&root, b"new")?.replace(name)?;
                }
                10 => {
                    symlink("other", &head).unwrap();
                    $m::Staged::new(&root, b"new")?.replace(name)?;
                }
                11 => {
                    fs::create_dir(&head).unwrap();
                    $m::Staged::new(&root, b"lost")?.replace(name)?;
                }
                12 => {
                    let commits = $m::create_commits(&root)?;
                    $m::Staged::new(&root, b"data")?.install(&commits, name)?;
                    assert_eq!(fs::read(dir.join("commits/head.json")).unwrap(), b"data");
                }
                13 => {
                    let file = File::open(dir.join("other")).unwrap();
                    $m::Staged::new(&root, b"lost")?.install(&file, name)?;
                }
                14 => {
                    let file = File::open(dir.join("other")).unwrap();
                    drop($m::Staged::new(&file, b"lost")?);
                }
                15 => {
                    fs::write(&head, b"old").unwrap();
                    $m::Staged::new(&root, &[71; 65537])?.replace(name)?;
                }
                _ => unreachable!(),
            };
            Ok("done".into())
        };
        let result = run().map_err(error);
        assert_eq!(fs::read(dir.join("other")).unwrap(), b"unchanged");
        (result, inspect(dir))
    }};
}
pub fn run() {
    let mut checked = 0;
    for case in 0..16 {
        let expected = exercise!(stock, case);
        let actual = exercise!(port, case);
        assert_eq!(actual, expected, "stage {case}");
        checked += 1;
        assert_eq!(expected.0.is_err(), matches!(case, 6 | 11 | 13 | 14));
    }
    println!("{checked} live origin pairs");
}
