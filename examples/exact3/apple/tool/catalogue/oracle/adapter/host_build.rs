fn at_host_words(row: u32, target: &str) -> Vec<String> {
    let mut args = Vec::new();
    loop {
        let mut word = vec![0; target.len().max(64)];
        let n = crate::at_bridge::at_host_build_word(row, args.len().try_into().unwrap(),
            target.as_bytes(), &mut word).unwrap();
        if n == -1 { return args; }
        assert!(n >= 0 && n as usize <= word.len());
        word.truncate(n as usize);
        args.push(String::from_utf8(word).unwrap());
    }
}

fn at_host_step(phase: u32, completed: usize, ok: bool) -> u32 {
    crate::at_bridge::at_host_build_next(phase, completed.try_into().unwrap(), ok).unwrap()
}

fn at_host_path_text(action: u32, target: &str) -> String {
    let mut path = vec![0; target.len() + 64];
    let n = crate::at_bridge::at_host_build_path(action, target.as_bytes(), &mut path).unwrap();
    assert!(n > 0 && n as usize <= path.len());
    path.truncate(n as usize);
    String::from_utf8(path).unwrap()
}

pub(crate) fn device_cargo(
    workspace: &Path,
    snapshots: &Path,
    args: &mut Vec<String>,
) -> Result<Command> {
    let mut phase = at_host_step(4, 0, true);
    let mut bytes = None;
    let mut wrapper = None;
    let mut failure = None;
    loop {
        let result = match phase {
            5 => DeviceWrapper::read(workspace).map(|v| bytes = Some(v)),
            6 => DeviceWrapper::publish(workspace, &at_public_join(workspace, snapshots),
                                        bytes.as_ref().unwrap()).map(|v| wrapper = Some(v)),
            7 => {
                let value = wrapper.as_ref().unwrap();
                return archive_command(args, value, &value.digest);
            }
            12 => return Err(failure.unwrap()),
            _ => unreachable!("invalid wrapper request"),
        };
        failure = result.err();
        phase = at_host_step(phase, 0, failure.is_none());
    }
}

pub(super) fn host_commands(workspace: &Path, target: &str) -> Result<Vec<(Command, Vec<String>)>> {
    let mut phase = at_host_step(2, 0, true);
    let mut commands = Vec::new();
    let mut snapshots = PathBuf::new();
    let mut failure = None;
    loop {
        match phase {
            3 => snapshots = PathBuf::from(at_host_path_text(phase, target)),
            4 => {
                let mut args = at_host_words((commands.len() + 1).try_into().unwrap(), target);
                match device_cargo(workspace, &snapshots, &mut args) {
                    Ok(command) => commands.push((command, args)),
                    Err(error) => failure = Some(error),
                }
                phase = 7;
            }
            8 => return Ok(commands),
            12 => return Err(failure.unwrap()),
            _ => unreachable!("invalid host recipe"),
        }
        phase = at_host_step(phase, commands.len(), failure.is_none());
    }
}

pub(super) fn host_recipes() -> Result<Vec<(Command, Vec<String>)>> {
    let mut phase = at_host_step(0, 0, true);
    let mut output = None;
    let mut failure = None;
    let mut metadata = None;
    loop {
        match phase {
            1 => {
                let words = at_host_words(0, "");
                match run(&words[0], &words[1..]) {
                    Ok(data) => output = Some(data),
                    Err(error) => failure = Some(error),
                }
            }
            2 => {
                let value: serde_json::Value = serde_json::from_str(output.as_ref().unwrap())
                    .map_err(|e| e.to_string())?;
                metadata = value["target_directory"].as_str().map(str::to_owned);
                phase = at_host_step(phase, 0, metadata.is_some());
                continue;
            }
            3 => return host_commands(&root(), metadata.as_deref().unwrap()),
            12 => return Err(failure.unwrap()),
            13 => return Err(at_host_path_text(phase, "").into()),
            _ => unreachable!("invalid metadata request"),
        }
        phase = at_host_step(phase, 0, failure.is_none());
    }
}

pub fn prepare_host() -> Result<HostInputs> {
    let mut commands = host_recipes()?.into_iter();
    let mut outputs = Vec::new();
    let mut phase = at_host_step(8, 0, true);
    let mut failure = None;
    let words = at_host_words(0, "");
    loop {
        match phase {
            9 => {
                let (cargo, mut args) = commands.next().unwrap();
                let (raw, cuts) = at_compile_words(&args);
                let (index, flag) = at_compile_option(&raw, &cuts, false);
                args.insert(index, flag);
                match run_recipe_command(&root(), cargo, &words[0], &args) {
                    Ok(value) => outputs.push(value),
                    Err(error) => failure = Some(error),
                }
            }
            10 => return host_artifacts(&outputs),
            12 => return Err(failure.unwrap()),
            _ => unreachable!("invalid host invocation"),
        }
        phase = at_host_step(phase, outputs.len(), failure.is_none());
    }
}
