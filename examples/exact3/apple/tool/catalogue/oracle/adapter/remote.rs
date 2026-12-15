use super::*;
use std::process::Command;

include!("catalogue_recipe.rs");

fn request(entry: u32) -> Failure {
    let mut result = [u32::MAX; 2];
    let mut dst = Vec::new();
    loop {
        let n = crate::at_bridge::at_catalogue_remote(entry, &mut result, &mut dst).unwrap();
        if n < 0 {
            dst.resize((-n).try_into().unwrap(), 0);
            continue;
        }
        assert!(n > 0);
        assert_eq!(result[1], 0);
        let message = String::from_utf8(dst[..n as usize].to_vec()).unwrap();
        return match result[0] {
            1 => Failure::Environment(message),
            tag => panic!("unknown K failure {tag}"),
        };
    }
}

pub(super) fn requires_mac() -> Failure { request(0) }
pub(crate) fn prepare(_: bool) -> Result<PathBuf> { Err(request(1)) }
pub(super) fn read(_: bool) -> Result<PathBuf> { Err(request(2)) }
pub fn prepare_host() -> Result<HostInputs> { Err(request(3)) }
pub(crate) fn device_cargo(_: &Path, _: &Path, _: &mut Vec<String>) -> Result<Command> {
    Err(request(4))
}
