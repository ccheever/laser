use crate::{check, snapshot::CheckerWork, BuildError, BuildMode, BuildRequest, Tools};
use std::path::Path;
use std::{collections::BTreeMap, fs};
pub fn check_collected(
    tools: &Tools,
    modules: &BTreeMap<String, Vec<u8>>,
    contract_dts: &str,
    expected_sources: &[String],
) -> Result<(), BuildError> {
    let mut job = [0; 4];
    let mut dir = None;
    let mut stage = std::path::PathBuf::new();
    let mut source = String::new();
    let mut iter = modules.iter();
    let mut current = None;
    let mut result: Result<(), BuildError> = Ok(());
    loop {
        let (name, bytes) = current.unwrap_or(("", &[][..]));
        let op = ts_k_ffi::policy::ffi::ts_collected(
            &mut job,
            result.is_ok(),
            current.is_some(),
            name.as_bytes(),
            bytes.len() as u64,
        )
        .unwrap();
        match op {
            1 => {
                result = tempfile::tempdir()
                    .map(|d| dir = Some(d))
                    .map_err(Into::into)
            }
            2 => {
                result = dir
                    .as_ref()
                    .unwrap()
                    .path()
                    .canonicalize()
                    .map(|p| stage = p)
                    .map_err(Into::into)
            }
            3 => current = iter.next().map(|(k, v)| (k.as_str(), v.as_slice())),
            4 => {
                result = fs::create_dir_all(stage.join(name).parent().unwrap()).map_err(Into::into)
            }
            5 => result = fs::write(stage.join(name), bytes).map_err(Into::into),
            6 => {
                result =
                    fs::write(stage.join("app.contract.d.ts"), contract_dts).map_err(Into::into)
            }
            7 => {
                result = fs::read_to_string(stage.join("app.ts"))
                    .map(|s| source = s)
                    .map_err(Into::into)
            }
            8 => {
                let mut work = CheckerWork::default();
                work.allow_ts_extensions = true;
                work.account(job[2] as usize);
                let req = BuildRequest {
                    app_dir: Path::new(""),
                    entry_file: "app.ts",
                    contract_dts,
                    expected_sources,
                    dep_root: None,
                    grants: Default::default(),
                    mode: BuildMode::Release,
                };
                result = check::types(
                    &tools.checker,
                    &stage,
                    &req,
                    &source,
                    &|cmd| cmd.output(),
                    None,
                    &work,
                )
                .map(drop);
            }
            9 => drop(dir.take()),
            10 | 12 => return result,
            11 => {
                let mut buf = vec![0; 32 + name.len()];
                let n = ts_k_ffi::cli::ffi::ts_invalid_input(name.as_bytes(), &mut buf).unwrap();
                buf.truncate(usize::try_from(n).unwrap());
                return Err(BuildError::new(
                    "contract-ts-input",
                    String::from_utf8(buf).unwrap(),
                ));
            }
            _ => panic!("invalid collected request"),
        }
    }
}
