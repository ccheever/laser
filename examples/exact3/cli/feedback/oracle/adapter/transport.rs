fn curl_request(
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    body: Option<&[u8]>,
) -> Result<(u16, String), String> {
    #[cfg(unix)]
    use std::os::unix::fs::OpenOptionsExt;
    let mut st = [0; 3];
    let mut op = 0;
    let mut config = vec![];
    let mut file = None;
    let mut temp = PathBuf::new();
    let mut child = None;
    let mut output = None;
    let mut result = Ok(());
    loop {
        op = k::xcli_transport(op, body.is_some(), result.is_ok(), &mut st).unwrap();
        result = match op {
            1 => {
                let mut g = vec![];
                for &(key, value) in headers {
                    for s in [key, value] {
                        g.extend_from_slice(&(s.len() as u32).to_le_bytes());
                        g.extend_from_slice(s.as_bytes());
                    }
                }
                let mut tmp = vec![0; g.len()];
                config.resize(g.len() * 2 + headers.len() * 8, 0);
                let n = k::xcli_headers(&g, &mut tmp, &mut config).unwrap();
                if n == -2 {
                    Err(collector_word(6))
                } else {
                    config.truncate(n.try_into().unwrap());
                    Ok(())
                }
            }
            2 => {
                let mut name = [0; 80];
                let n = k::xcli_body_name(identity::mint_uuid_v4().as_bytes(), &mut name).unwrap();
                temp = env::temp_dir()
                    .join(std::str::from_utf8(&name[..n.try_into().unwrap()]).unwrap());
                let mut opts = OpenOptions::new();
                opts.write(true).create_new(true);
                #[cfg(unix)]
                opts.mode(k::xcli_body_mode().unwrap());
                opts.open(&temp)
                    .map(|v| file = Some(v))
                    .map_err(|e| format!("create temp feedback body: {e}"))
            }
            3 => file
                .as_mut()
                .unwrap()
                .write_all(body.unwrap())
                .map_err(|e| format!("write temp feedback body: {e}")),
            4 => file
                .take()
                .unwrap()
                .flush()
                .map_err(|e| format!("flush temp feedback body: {e}")),
            5 => {
                let path = temp.display().to_string();
                let mut argv = vec![0; method.len() + url.len() + path.len() + 128];
                let n = k::xcli_feedback_argv(
                    method.as_bytes(),
                    url.as_bytes(),
                    path.as_bytes(),
                    body.is_some(),
                    &mut argv,
                )
                .unwrap();
                let mut args = std::str::from_utf8(&argv[..n.try_into().unwrap()])
                    .unwrap()
                    .split('\0');
                let mut cmd = Command::new(args.next().unwrap());
                cmd.args(args)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped());
                cmd.spawn()
                    .map(|c| child = Some(c))
                    .map_err(|e| format!("curl failed: {e}"))
            }
            6 => match child.as_mut().unwrap().stdin.take() {
                Some(mut stdin) => stdin
                    .write_all(&config)
                    .map_err(|e| format!("write curl config: {e}")),
                None => Ok(()),
            },
            7 => child
                .take()
                .unwrap()
                .wait_with_output()
                .map(|v| output = Some(v))
                .map_err(|e| format!("curl failed: {e}")),
            8 => {
                let _ = fs::remove_file(&temp);
                result
            }
            9 => {
                let out = output.unwrap();
                let ok = out.status.success();
                return http_result(ok, if ok { &out.stdout } else { &out.stderr });
            }
            10 => return Err(result.unwrap_err()),
            _ => unreachable!("unexpected transport operation {op}"),
        }
    }
}
