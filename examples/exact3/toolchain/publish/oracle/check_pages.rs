// Run the two installers with identical, fallible directory and file operations.
use exact_toolchain::catalog::{CATALOG_DIR, CATALOG_FILE};
use std::cell::RefCell;
type File = usize;
type Result<T> = std::result::Result<T, usize>;
type Event = (u8, File, String, Vec<u8>);
thread_local! {
    static HOST: RefCell<(usize,Vec<Event>)> = const { RefCell::new((0,Vec::new())) };
}
fn request(kind: u8, dir: File, name: &str, data: &[u8]) -> Result<usize> {
    HOST.with(|host| {
        let mut h = host.borrow_mut();
        h.1.push((kind, dir, name.into(), data.to_vec()));
        let n = h.1.len();
        if h.0 == n { Err(n) } else { Ok(n) }
    })
}
fn ensure_subdir(parent: &File, name: &str) -> Result<File> {
    request(1, *parent, name, &[])
}
fn install_immutable_file(dir: &File, name: &str, data: &[u8]) -> Result<()> {
    request(2, *dir, name, data).map(drop)
}
fn install_atomic_file(dir: &File, name: &str, data: &[u8]) -> Result<()> {
    request(3, *dir, name, data).map(drop)
}
include!("reference_pages.rs");
include!("pages_driver.rs");

pub fn compare(n: u64, t: u64) -> bool {
    let value = PreparedCatalog {
        head_bytes: n.to_be_bytes().to_vec(),
        history_pages: (0..n % 6)
            .map(|i| {
                let hash = match (n >> 9) % 4 {
                    0 => String::new(),
                    1 => format!("é/{t}"),
                    _ => format!("{:064x}", t.wrapping_add(i)),
                };
                (hash, (n ^ i).to_le_bytes()[..(t % 9) as usize].to_vec())
            })
            .collect(),
    };
    let invoke = |install: fn(&PreparedCatalog, &File) -> Result<()>| {
        HOST.with(|host| host.borrow_mut().0 = (t % 10) as usize);
        let result = install(&value, &0);
        let trace = HOST.with(|host| std::mem::take(&mut host.borrow_mut().1));
        (result, trace)
    };
    let expected = invoke(PreparedCatalog::install);
    let actual = invoke(PreparedCatalog::xtc_install_pages);
    assert_eq!(actual, expected, "catalog {n} {t}");
    actual.0.is_ok()
}
