include!(concat!(env!("WINDOWS_WORK"), "/abi/windows.rs"));
use std::path::{Path, PathBuf};

fn loan<T: Default + Clone>(mut writer: impl FnMut(&mut [T]) -> Result<i64, LaserError>) -> Vec<T> {
    let n = writer(&mut []).unwrap();
    if n == 0 {
        return Vec::new();
    }
    let need = u32::try_from(-n).unwrap();
    let mut buf = vec![T::default(); need as usize];
    assert_eq!(writer(&mut buf).unwrap(), -n);
    buf
}
pub fn words(writer: impl FnMut(&mut [u32]) -> Result<i64, LaserError>) -> Vec<u32> {
    loan(writer)
}
pub fn bytes(writer: impl FnMut(&mut [u8]) -> Result<i64, LaserError>) -> Vec<u8> {
    loan(writer)
}
pub fn append(out: &mut String, writer: impl FnMut(&mut [u8]) -> Result<i64, LaserError>) {
    out.push_str(std::str::from_utf8(&bytes(writer)).unwrap());
}
pub fn paths(root: &Path, sources: &mut Vec<PathBuf>, data: &[u8]) {
    sources.extend(
        std::str::from_utf8(data)
            .unwrap()
            .lines()
            .map(|p| root.join(p)),
    );
}
