#[cfg(all(test, target_os = "macos"))]
impl Options {
    pub(crate) fn canvas_archive_build(
        self,
        app: &Path,
        out: &Path,
        target_dir: &Path,
        plan: &exact_plan::Plan,
        target: &str,
    ) -> Result<std::process::Command> {
        let mut kind = None;
        let mut manifest = PathBuf::new();
        let mut args = Vec::new();
        for op in canvas_program(2) {
            match op {
                16 => kind = Some(ResidentKind::for_plan(&plan.encode(), true)?),
                12 => manifest = write_shim(app, out, kind.unwrap(), false)?,
                17 => {
                    args = cargo_args(
                        &[&canvas_request(17)],
                        target,
                        target_dir,
                        &manifest,
                        &Configuration::for_plan(plan).rust_flags(kind.unwrap(), self.development),
                    )?
                }
                18 => {
                    let workspace = root();
                    let mut command = catalogue::device_cargo(&workspace, target_dir, &mut args)?;
                    command.current_dir(workspace).args(args);
                    return Ok(command);
                }
                _ => unreachable!(),
            }
        }
        unreachable!()
    }
}
