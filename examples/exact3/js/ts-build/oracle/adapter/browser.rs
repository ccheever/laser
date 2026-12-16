use ts_k_ffi::local::ffi as k;
fn bridge(browser: bool) -> Vec<u8> {
    let mut buf = vec![0; 4096];
    let n = k::ts_bridge(browser, &mut buf).unwrap();
    buf.truncate(usize::try_from(n).unwrap());
    buf
}
pub(super) fn stage(app: &Path, stage: &Path, id: &str, runtime: bool) -> Result<(), BuildError> {
    let mut schema = None;
    let mut text = String::new();
    let mut op = 0;
    let mut status: Result<(), BuildError> = Ok(());
    loop {
        op = k::ts_stage_local(op, status.is_ok(), runtime).unwrap();
        status = match op {
            1 => local::interface(app, id)
                .map(|s| schema = Some(s))
                .map_err(bundle_error),
            2 => fs::create_dir_all(stage.join("node_modules/local")).map_err(Into::into),
            3 => fs::write(stage.join(BRIDGE), bridge(false)).map_err(Into::into),
            4 => {
                text = SchemaLoan::generate(schema.as_ref().unwrap(), id, runtime);
                Ok(())
            }
            5 => fs::write(stage.join(format!("node_modules/{id}.ts")), &text).map_err(Into::into),
            6 | 7 => return status,
            _ => unreachable!(),
        }
    }
}
pub fn bundle_local_esm(
    req: &crate::BuildRequest<'_>,
    modules: &[&str],
) -> Result<String, BuildError> {
    let mut job = [0; 3];
    let mut status: Result<(), BuildError> = Ok(());
    let mut tools: Option<crate::Tools> = None;
    let mut snapshot: Option<crate::snapshot::Snapshot> = None;
    let mut linked: Option<tempfile::TempDir> = None;
    let mut stage = std::path::PathBuf::new();
    let mut path = std::path::PathBuf::new();
    let mut source = String::new();
    let mut result = String::new();
    loop {
        let op = k::ts_local(&mut job, status.is_ok(), modules.len().try_into().unwrap()).unwrap();
        status = match op {
            1 => crate::Tools::resolve().map(|v| tools = Some(v)),
            2 => crate::snapshot::copy(req).map(|v| snapshot = Some(v)),
            3 => snapshot
                .as_ref()
                .unwrap()
                .path()
                .canonicalize()
                .map(|v| stage = v)
                .map_err(Into::into),
            4 => crate::snapshot::input(&stage, req.entry_file).map(|v| path = v),
            5 => fs::read_to_string(&path)
                .map(|v| source = v)
                .map_err(Into::into),
            6 => fs::write(stage.join("app.contract.d.ts"), req.contract_dts).map_err(Into::into),
            7 => crate::check::types(
                &tools.as_ref().unwrap().checker,
                &stage,
                req,
                &source,
                &|c| c.output(),
                None,
                &snapshot.as_ref().unwrap().work,
            )
            .map(drop),
            8 => tempfile::tempdir_in(&stage)
                .map(|v| linked = Some(v))
                .map_err(Into::into),
            9 => {
                let i = job[1] as usize;
                fs::write(
                    linked.as_ref().unwrap().path().join(format!("m{i}.mjs")),
                    modules[i],
                )
                .map_err(Into::into)
            }
            10 => fs::write(stage.join(BRIDGE), bridge(true)).map_err(Into::into),
            11 => std::process::Command::new(tools.as_ref().unwrap().bundler())
                .current_dir(linked.as_ref().unwrap().path())
                .args(crate::driver::argv(3, "", &[]))
                .env_remove("NODE_PATH")
                .output()
                .map_err(BuildError::from)
                .and_then(|out| {
                    if !out.status.success() {
                        return Err(bundle_error(String::from_utf8_lossy(&out.stderr).trim()));
                    }
                    String::from_utf8(out.stdout)
                        .map(|v| result = v)
                        .map_err(|e| bundle_error(e.to_string()))
                }),
            12 => {
                result = crate::driver::bind(&result);
                Ok(())
            }
            13 => {
                drop(linked.take());
                continue;
            }
            14 => {
                drop(snapshot.take());
                continue;
            }
            15 => return Ok(result),
            16 => return Err(status.unwrap_err()),
            _ => unreachable!(),
        }
    }
}
