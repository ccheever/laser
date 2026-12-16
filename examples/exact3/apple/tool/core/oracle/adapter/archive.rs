use std::process::Command;
fn path(mode: u32, d: &Path, c: &str, t: &str, p: &str) -> PathBuf {
    OsString::from_vec(output(|dst| {
        k::at_core_path(
            mode,
            d.as_os_str().as_bytes(),
            c.as_bytes(),
            t.as_bytes(),
            p.as_bytes(),
            dst,
        )
    }))
    .into()
}
fn archive_path(p: &Path) -> Result<&str> {
    p.to_str().ok_or_else(|| error(1, "").into())
}
fn core_links(out: &Path, source: &str) -> Result<String> {
    let name = path(4, out, "", "", "");
    let current = fs::read(&name);
    if k::at_core_update_links(
        current.is_ok(),
        current.as_deref().unwrap_or_default(),
        source.as_bytes(),
    )
    .unwrap()
    {
        fs::write(&name, source).map_err(|e| e.to_string())?;
    }
    Ok(archive_path(&name)?.to_owned())
}
enum Reply {
    Ready(Command, Vec<String>),
    Archive(PathBuf),
}
impl Reply {
    fn archive(self) -> PathBuf {
        match self {
            Self::Archive(p) => p,
            _ => unreachable!(),
        }
    }
}
fn drive(
    mode: u32,
    out: &Path,
    p: &CoreArchivePlan,
    source: Option<&str>,
    extra: &[&str],
    command_only: bool,
) -> Result<Reply> {
    let (_, lib) = admit(p.development, &p.catalogue, &p.piece)?;
    let dir = path(mode, out, "", "", "");
    let mut job = [0; 4];
    let (mut action, mut failure) = (0, None);
    let mut generated = None;
    let mut cargo: Option<Command> = None;
    let mut args = vec![];
    let mut messages = String::new();
    let mut result = None;
    loop {
        action = k::at_build_target_core_archive(
            mode,
            source.is_some(),
            command_only,
            action,
            failure.is_none(),
            &mut job,
        )
        .unwrap();
        match action {
            9 if command_only => return Ok(Reply::Ready(cargo.unwrap(), args)),
            9 => return Ok(Reply::Archive(result.unwrap())),
            10 => return Err(failure.unwrap()),
            _ => {}
        }
        let completion = (|| -> Result<()> {
            match action {
                1 => fs::create_dir_all(out).map_err(|e| e.to_string())?,
                2 => generated = Some(core_links(out, source.unwrap())?),
                3 => {
                    let d = archive_path(&dir)?;
                    args = if mode >= 2 {
                        dynamic_recipe(d, &p.target, &p.catalogue, &p.piece, extra)
                    } else {
                        core_archive_recipe(d, p, generated.as_deref())?
                    };
                }
                4 => cargo = Some(catalogue::device_cargo(&root(), &dir, &mut args)?),
                5 => {
                    let (data, ends) = concat(p.mac_store_sources.iter().map(String::as_str));
                    let env = output(|dst| {
                        k::at_core_environment(
                            p.mac_store.is_some(),
                            p.mac_store
                                .as_deref()
                                .unwrap_or(Path::new(""))
                                .as_os_str()
                                .as_bytes(),
                            &data,
                            &ends,
                            p.deployment_target.is_some(),
                            p.deployment_target
                                .as_deref()
                                .unwrap_or_default()
                                .as_bytes(),
                            dst,
                        )
                    });
                    for pair in frames(&env).chunks_exact(2) {
                        cargo
                            .as_mut()
                            .unwrap()
                            .env(OsStr::from_bytes(pair[0]), OsStr::from_bytes(pair[1]));
                    }
                }
                6 => {
                    messages = catalogue::run_recipe_command(
                        &root(),
                        cargo.take().unwrap(),
                        "cargo",
                        &args,
                    )?
                }
                7 => {
                    result = Some(
                        artifact_archive(&messages, &lib)
                            .ok_or_else(|| Failure::Internal(error(2, &lib)))?,
                    )
                }
                8 => drop(cargo.take()),
                _ => unreachable!(),
            }
            Ok(())
        })();
        if let Err(e) = completion {
            failure.get_or_insert(e);
        }
    }
}
impl Selected {
    pub(super) fn archive(
        &self,
        out: &Path,
        o: Options,
        prebuilt: &Path,
        (c, t, p): (&str, &str, &str),
        std: bool,
    ) -> Result<PathBuf> {
        let mode = k::at_core_route(self.state()).unwrap();
        if mode == 5 {
            return Ok(path(mode, prebuilt, c, t, p));
        }
        let target = if mode == 2 {
            catalogue::target(o.simulator)
        } else {
            t
        };
        let plan = self.ios_plan(o.development, (c, target, p), std);
        Ok(drive(mode, out, &plan, self.links.as_deref(), &[], false)?.archive())
    }
}
pub fn build_target_core_archive(out: &Path, p: &CoreArchivePlan, s: &str) -> Result<PathBuf> {
    Ok(drive(p.tier2 as u32, out, p, Some(s), &[], false)?.archive())
}
pub fn build_target_dynamic_core_archive(
    out: &Path,
    target: &str,
    deploy: Option<&str>,
) -> Result<PathBuf> {
    let args = words(output(|dst| {
        k::at_build_target_dynamic_core_archive(target.as_bytes(), dst)
    }));
    let mut p = Selected::from_state(3).ios_plan(true, (&args[0], target, &args[1]), false);
    p.deployment_target = deploy.map(String::from);
    let extra: Vec<_> = args[2..].iter().map(String::as_str).collect();
    Ok(drive(3, out, &p, None, &extra, false)?.archive())
}
#[cfg(test)]
pub(super) fn command(
    out: &Path,
    o: Options,
    (c, p): (&str, &str),
    product: &Selected,
) -> Result<(Command, Vec<String>)> {
    let plan = product.ios_plan(o.development, (c, catalogue::target(o.simulator), p), false);
    match drive(
        plan.tier2 as u32,
        out,
        &plan,
        product.links.as_deref(),
        &[],
        true,
    )? {
        Reply::Ready(c, a) => Ok((c, a)),
        _ => unreachable!(),
    }
}
