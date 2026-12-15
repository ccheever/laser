use exact_fs::FsOp::{self, *};
const OPS: [FsOp; 19] = [
    ReadFile,
    WriteFile,
    AppendFile,
    AtomicWriteFile,
    ReadDir,
    Mkdir,
    Remove,
    Stat,
    Rename,
    CopyFile,
    Realpath,
    Lstat,
    Readlink,
    Access,
    Chmod,
    Symlink,
    Digest,
    Flock,
    Unlock,
];

#[cfg(not(bench))]
fn main() {
    windows::cases();
    policy::cases();
    more::cases();
    io::cases();
    grant::cases();
    paths::cases();
    let source = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/seeded.rs"));
    let mut cases = Vec::new();
    for tail in source.split("FsOp::").skip(1) {
        let name = tail
            .split(|c: char| !c.is_ascii_alphanumeric())
            .next()
            .unwrap();
        cases.push(
            OPS.iter()
                .copied()
                .find(|op| format!("{op:?}") == name)
                .unwrap(),
        );
    }
    cases.extend(OPS);
    let mut seed = 0xfe310045u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(OPS[seed as usize % OPS.len()]);
    }
    for (i, op) in cases.into_iter().enumerate() {
        let (r, w) = op.required();
        let mask = r as u32 + 2 * w as u32;
        println!("pub fn test_efs_op_{i}() -> bool:\n\treturn efs_required({0})=={mask} and efs_second({0})=={1}", op as u32, op.takes_second_path());
    }
    policy::direct();
    grant::custom();
    fixtures::cases(source);
    paths::publication();
    more::completions();
    grant::failures();
    policy::lease_table();
    paths::guard_rows();
    paths::unix_cases();
    paths::native_cases();
    paths::routing();
    regress::cases();
}

#[cfg(not(bench))]
mod windows;
fn bytes(b: &[u8]) -> String {
    let text: String = b.iter().map(|x| format!("\\x{x:02x}")).collect();
    format!("b\"{text}\"")
}
#[cfg(not(bench))]
mod grant;
#[cfg(not(bench))]
mod io;
#[cfg(not(bench))]
mod more;
#[cfg(not(bench))]
mod paths;
#[cfg(not(bench))]
mod policy;

#[cfg(not(bench))]
mod fixtures;

#[cfg(not(bench))]
mod regress;
