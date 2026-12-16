use super::*;

pub(super) fn run(
    tools: &Tools,
    req: &BuildRequest<'_>,
    public_env: &PublicEnv,
    output: &ToolOutput<'_>,
    mut roots: Option<snapshot::PackageRoots>,
) -> Result<BuiltBundle, BuildError> {
    let mut snapshot: Option<snapshot::Snapshot> = None;
    let mut stage = PathBuf::new();
    let mut entry = PathBuf::new();
    let mut source = String::new();
    let mut grants = req.grants;
    let mut checker = None;
    let mut result = None;
    let skip = matches!(
        req.mode,
        BuildMode::Development {
            skip_typecheck: true
        }
    );
    let mut local = false;
    let mut op = 0;
    let mut status: Result<(), BuildError> = Ok(());
    loop {
        op = ts_k_ffi::policy::ffi::ts_build(op, status.is_ok(), roots.is_some(), local, skip)
            .unwrap();
        status = match op {
            1 => snapshot::copy(req).map(|s| snapshot = Some(s)),
            2 => snapshot::copy_hoisted(req, roots.as_mut().unwrap()).map(|s| snapshot = Some(s)),
            3 => snapshot
                .as_ref()
                .unwrap()
                .path()
                .canonicalize()
                .map(|p| stage = p)
                .map_err(Into::into),
            4 => snapshot::input(&stage, req.entry_file).map(|p| entry = p),
            5 => fs::read_to_string(&entry)
                .map(|s| source = s)
                .map_err(Into::into),
            6 => {
                snapshot::entry_source(&entry, &source, grants).map(|pair| (source, grants) = pair)
            }
            7 => {
                local = local::enabled(&stage);
                Ok(())
            }
            8 => {
                source.push_str(local::REEXPORT);
                Ok(())
            }
            9 => fs::write(&entry, &source).map_err(Into::into),
            10 => fs::write(stage.join("app.contract.d.ts"), req.contract_dts).map_err(Into::into),
            11 => check::types(
                &tools.checker,
                &stage,
                req,
                &source,
                output,
                roots.as_ref(),
                &snapshot.as_ref().unwrap().work,
            )
            .map(|s| checker = Some(s)),
            12 => bundle(
                tools,
                &stage,
                req,
                public_env,
                grants,
                checker.take(),
                output,
            )
            .map(|s| result = Some(s)),
            13 | 14 => {
                drop(snapshot.take());
                continue;
            }
            15 => return Ok(result.unwrap()),
            16 => return Err(status.unwrap_err()),
            _ => unreachable!(),
        };
    }
}
