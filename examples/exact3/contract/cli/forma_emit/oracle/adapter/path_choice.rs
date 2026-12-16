fn design_choice(app: &contract::forma_params::AppParams, flags: u32) -> String {
    let mut input = 1u32.to_le_bytes().to_vec();
    input.extend(flags.to_le_bytes());
    input.extend(crate::fe::app_completion(app));
    text(ffi::cli_fe_gen_design, &input)
}

fn gen_path(
    app: &contract::forma_params::AppParams,
    design: Option<PathBuf>,
    input: &Path,
    root: &Path,
    contract: &Path,
) -> Option<PathBuf> {
    let flags = u32::from(design.is_some())
        | (u32::from(input == root) << 1)
        | (u32::from(input == contract) << 2);
    let answer = design_choice(app, flags);
    match answer.as_bytes()[0] {
        b'P' => design,
        b'F' => Some(root.join(&answer[1..])),
        b'E' => None,
        _ => unreachable!(),
    }
}

fn gen_read_error(
    app: &contract::forma_params::AppParams,
    exists: bool,
    error: std::io::Error,
) -> std::io::Result<String> {
    let answer = design_choice(app, 8 | (u32::from(exists) << 4));
    match answer.as_bytes()[0] {
        b'R' => Err(error),
        b'S' => Ok(answer[1..].to_owned()),
        _ => unreachable!(),
    }
}
