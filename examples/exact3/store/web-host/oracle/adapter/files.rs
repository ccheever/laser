use crate::pool::Pool;
use exact_store_api::{Epoch, Refusal};
use exact_store_files::{FileLayer, FileNumber, Refusal as Error};
use exact_store_web::Host;
use kbridge::ffi as k;
use std::path::Path;
#[link(wasm_import_module = "host")]
extern "C" {
    fn len(file: FileNumber) -> i64;
    fn read(file: u32, at: u64, dst: *mut u8, n: usize) -> i32;
    fn write(file: u32, at: u64, src: *const u8, n: usize) -> i32;
    fn truncate(file: u32, n: u64) -> i32;
    fn flush(file: u32) -> i32;
    fn files() -> usize;
    fn allowance() -> i64;
    fn visit(key: *const u8, n: usize, value: *const u8, m: usize) -> i32;
}
pub(crate) struct WorkerFiles;
pub(crate) fn pool_files() -> usize {
    unsafe { files() }
}
pub(crate) fn emit(key: &[u8], value: Option<&[u8]>) -> bool {
    let (ptr, n) = value.map_or((std::ptr::null(), 0), |v| (v.as_ptr(), v.len()));
    let result = unsafe { visit(key.as_ptr(), key.len(), ptr, n) };
    k::wh_file(9, result.into()).unwrap() != 0
}
impl Host for Pool<WorkerFiles> {
    type Files = Self;
    fn files(&self, _: &Path) -> Result<Self, Refusal> {
        Ok(self.clone())
    }
    fn busy(&self, _: &Path) -> bool {
        k::wh_file(7, 0).unwrap() != 0
    }
    fn claim_writer(&self, _: &mut Self, _: Epoch) -> Result<(), Refusal> {
        match k::wh_file(8, 0).unwrap() {
            0 => Ok(()),
            _ => unreachable!(),
        }
    }
    fn allowance(&self, _: &Self) -> Option<u64> {
        match k::wh_file(6, unsafe { allowance() }).unwrap() {
            u64::MAX => None,
            n => Some(n),
        }
    }
}
fn status(code: i64, reason: &str) -> Result<u64, Error> {
    match k::wh_status(code).unwrap() {
        0 => Ok(code as u64),
        1 => Err(Error::NotFound),
        2 => Err(Error::ShortRead),
        3 => Err(Error::NoSpace),
        4 => Err(Error::Host(reason.into())),
        _ => unreachable!(),
    }
}
impl FileLayer for WorkerFiles {
    fn len(&mut self, f: u32) -> Result<u64, Error> {
        status(unsafe { len(f) }, "could not read the store file length")
    }
    fn read(&mut self, f: u32, a: u64, d: &mut [u8]) -> Result<(), Error> {
        status(
            unsafe { read(f, a, d.as_mut_ptr(), d.len()) }.into(),
            "could not read a store file",
        )
        .map(drop)
    }
    fn write(&mut self, f: u32, a: u64, b: &[u8]) -> Result<(), Error> {
        status(
            unsafe { write(f, a, b.as_ptr(), b.len()) }.into(),
            "could not write a store file",
        )
        .map(drop)
    }
    fn truncate(&mut self, f: u32, n: u64) -> Result<(), Error> {
        status(
            unsafe { truncate(f, n) }.into(),
            "could not truncate a store file",
        )
        .map(drop)
    }
    fn flush(&mut self, f: u32) -> Result<(), Error> {
        status(unsafe { flush(f) }.into(), "could not flush a store file").map(drop)
    }
}
