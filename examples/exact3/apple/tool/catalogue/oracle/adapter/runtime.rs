fn names(simulator: bool) -> (&'static str, &'static str, &'static str) {
    static LABELS: [std::sync::OnceLock<(String,String,String)>; 2] =
        [std::sync::OnceLock::new(), std::sync::OnceLock::new()];
    let label = |role| at_catalogue_label_string(role, simulator);
    let values = LABELS[simulator as usize].get_or_init(|| (label(1),label(2),label(3)));
    (&values.0, &values.1, &values.2)
}

fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let (data, cuts) = at_compile_words(args);
    let i = crate::at_bridge::at_runtime_flag(&data, &cuts, name.as_bytes()).unwrap();
    args.get(i as usize).map(String::as_str)
}

fn at_runtime_fields(args: &[String]) -> (Vec<u32>, Vec<u32>) {
    let (data, cuts) = at_compile_words(args);
    let mut words = vec![0; 4 + args.len()*2];
    let n = crate::at_bridge::at_catalogue_arguments(&data, &cuts, &mut words).unwrap();
    assert!(n >= 4);
    words.truncate(n as usize);
    (cuts, words)
}

fn cargo_options_end(args: &[String]) -> usize {
    at_runtime_fields(args).1[0] as usize
}

fn recipe_configs(args: &[String]) -> impl Iterator<Item = &str> {
    let (cuts, words) = at_runtime_fields(args);
    let mut values = Vec::new();
    for pair in words[4..].chunks_exact(2) {
        let mut slot = [0; 2];
        assert!(crate::at_bridge::at_runtime_config(&cuts, pair[0], pair[1], &mut slot).unwrap());
        let start = slot[1] as usize;
        values.push(&args[slot[0] as usize][start..start+(pair[1]-pair[0]) as usize]);
    }
    values.into_iter()
}

fn archive_directory(workspace: &Path, args: &[String]) -> Result<PathBuf> {
    let (data, cuts) = at_compile_words(args);
    at_compile_path(workspace, &data, &cuts, true)
}

fn archive_path(workspace: &Path, args: &[String]) -> Result<PathBuf> {
    let (data, cuts) = at_compile_words(args);
    at_compile_path(workspace, &data, &cuts, false)
}

fn package(args: &[String]) -> Result<&str> {
    at_publish_flag(args, 1)
}

fn recipe_target(args: &[String]) -> Result<&str> {
    at_publish_flag(args, 2)
}

impl Catalogue {
    fn read(&self, simulator: bool) -> Result<PathBuf> {
        let mut phase = 0;
        let mut error = None;
        loop {
            phase = crate::at_bridge::at_runtime_read(phase, self.inputs.bypass.is_some(), error.is_none()).unwrap();
            error = match phase {
                1 => verify(&self.directory, simulator, &self.key).err(),
                2 => self.inputs.snapshot.verify().err(),
                3 => return Ok(self.directory.clone()),
                4 => return Err(at_tier_error(4, simulator, self.inputs.bypass.unwrap())),
                5 => return Err(error.unwrap()),
                _ => unreachable!("invalid read request"),
            };
        }
    }
}

fn run_catalogue_command(
    workspace: &Path,
    mut command: std::process::Command,
    program: &str,
    args: &[String],
    paths: &[PathBuf],
) -> Result<String> {
    use std::os::unix::ffi::OsStringExt;
    let mut bytes = Vec::new();
    let mut ends = Vec::new();
    for path in paths {
        bytes.extend_from_slice(path.as_os_str().as_encoded_bytes());
        ends.push(bytes.len().try_into().unwrap());
    }
    let mut entry = vec![0; bytes.len() + ends.len() + 64];
    let n = crate::at_bridge::at_runtime_loader(&bytes, &ends, &mut entry).unwrap();
    assert!(n > 0 && n as usize <= entry.len());
    entry.truncate(n as usize);
    let mut key = [0; 64];
    let count = crate::at_bridge::at_catalogue_literal(2, &mut key).unwrap();
    let name = std::str::from_utf8(&key[..count as usize]).unwrap();
    match entry.remove(0) {
        1 => { command.env_remove(name); }
        2 => { command.env(name, std::ffi::OsString::from_vec(entry)); }
        3 => return Err(String::from_utf8(entry).unwrap().into()),
        _ => unreachable!("invalid loader entry"),
    }
    run_recipe_command(workspace, command, program, args)
}
