use exact_auth_oauth::AuthError;
pub fn fill(
    mut headers: Vec<(String, String)>,
    seal: &str,
    granted: impl Fn(&str) -> bool,
    mut read: impl FnMut(&str) -> Result<Option<String>, AuthError>,
) -> Result<Vec<(String, String)>, String> {
    for (header, value) in &mut headers {
        let mut job = [0; 5];
        let mut buf = vec![0; value.len().max(16)];
        let (mut reply, mut answer) = (0, String::new());
        loop {
            let action = ad_bindings::ad_fill(
                header.as_bytes(),
                value.as_bytes(),
                seal.as_bytes(),
                reply,
                answer.as_bytes(),
                &mut job,
                &mut buf,
            )
            .unwrap();
            let name = || &value[job[3] as usize..job[4] as usize];
            match action {
                1 => reply = u32::from(granted(name())),
                2 => {
                    (reply, answer) = match read(name()) {
                        Ok(None) => (0, String::new()),
                        Ok(Some(text)) => (1, text),
                        Err(error) => (2, error.to_string()),
                    }
                }
                3 | 5 => {
                    buf.truncate(job[2] as usize);
                    let text = String::from_utf8(buf).unwrap();
                    if action == 5 {
                        return Err(text);
                    }
                    *value = text;
                    break;
                }
                4 => buf.resize(buf.len().checked_mul(2).unwrap(), 0),
                _ => unreachable!("invalid continuation"),
            }
        }
    }
    Ok(headers)
}
