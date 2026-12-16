fn act_status(cwd: &Path) -> Outcome {
    settings(0, Some(cwd), 0, 0, None)
}
fn act_set_mode(cwd: &Path, mode: ConsentMode, include: bool) -> Outcome {
    settings(1, Some(cwd), feedback_gate(&mode), u32::from(include), None)
}
fn act_source_disclosure(allow: bool) -> Outcome {
    settings(2, None, 0, u32::from(allow) << 1, None)
}
fn act_cohort(cwd: &Path, request: &Request) -> Outcome {
    settings(3, Some(cwd), 0, 0, request.string("label"))
}
fn act_reset_id() -> Outcome {
    settings(4, None, 0, 0, None)
}
fn settings(
    kind: u32,
    cwd: Option<&Path>,
    mut mode: u32,
    mut flags: u32,
    argument: Option<&str>,
) -> Outcome {
    let mut op = 0;
    let mut st = [0; 2];
    let mut label = String::new();
    let mut raw = vec![];
    let mut key = String::new();
    let mut workspace = String::new();
    let mut endpoint = String::new();
    let mut display = String::new();
    let mut result = Ok(());
    loop {
        op = k::xcli_settings_step(kind, op, result.is_ok(), &mut st).unwrap();
        result = match op {
            1 => {
                let c = effective_consent(cwd.unwrap());
                mode = feedback_gate(&c.mode);
                flags =
                    u32::from(c.include_surface) | (u32::from(c.cohort_project_id.is_some()) << 2);
                label = c.cohort_project_id.unwrap_or_default();
                Ok(())
            }
            2 => {
                raw = load_config();
                if kind == 0 {
                    flags |= u32::from(identity::config(0, &raw, "", "", false).1[0] != 0) << 1;
                }
                Ok(())
            }
            3 => {
                workspace = compute_workspace_id(cwd.unwrap());
                Ok(())
            }
            4 => {
                flags |= u32::from(is_ephemeral_env()) << 3;
                Ok(())
            }
            5 => {
                flags |= u32::from(is_agent_sandbox_env()) << 4;
                Ok(())
            }
            6 => {
                flags |= u32::from(ingest_token().is_some()) << 5;
                Ok(())
            }
            7 => {
                endpoint = collector_endpoint(None);
                Ok(())
            }
            8 => {
                display = collector_endpoint(None);
                Ok(())
            }
            9 | 14 => {
                let mut cap = workspace.len() + endpoint.len() + display.len() + label.len() + 320;
                loop {
                    let mut d = vec![0; cap];
                    let mut text = vec![0; cap];
                    let mut sizes = [0];
                    let n = k::xcli_settings_result(
                        if op == 14 { 5 } else { kind },
                        mode,
                        flags,
                        label.as_bytes(),
                        workspace.as_bytes(),
                        endpoint.as_bytes(),
                        display.as_bytes(),
                        &mut d,
                        &mut text,
                        &mut sizes,
                    )
                    .unwrap();
                    if n == -1 {
                        cap *= 2;
                        continue;
                    }
                    text.truncate(sizes[0] as usize);
                    let msg = String::from_utf8(text).unwrap();
                    if n == 0 {
                        return malformed(msg);
                    }
                    return Outcome::new(
                        serde_json::from_slice(&d[..n.try_into().unwrap()]).unwrap(),
                        msg,
                    );
                }
            }
            10 => local_label(true, argument)
                .map(|v| label = v)
                .ok_or_else(String::new),
            11 => reset_machine_salt().map(|v| label = v),
            12 => {
                key = canonical_project_key(cwd.unwrap());
                Ok(())
            }
            13 => {
                let (operation, flag) = match kind {
                    1 => (4 + mode, flags & 1 != 0),
                    2 => (2, flags & 2 != 0),
                    3 => (3, false),
                    _ => unreachable!(),
                };
                save_config(&identity::config(operation, &raw, &key, &label, flag).0)
            }
            15 => return malformed(result.unwrap_err()),
            _ => unreachable!(),
        }
    }
}
