use exact_auth_oauth::AuthError;

const LIMIT: &str = "header exceeds portable slice size";
fn capacity(current: usize, minimum: usize) -> Result<usize, String> {
    let n = ad_bindings::ad_capacity(current.try_into().unwrap(), minimum.try_into().unwrap())
        .unwrap() as usize;
    if n == 0 {
        return Err(LIMIT.into());
    }
    Ok(n)
}

pub fn fill(
    mut headers: Vec<(String, String)>,
    seal: &str,
    granted: impl Fn(&str) -> bool,
    mut read: impl FnMut(&str) -> Result<Option<String>, AuthError>,
) -> Result<Vec<(String, String)>, String> {
    let count = u32::try_from(headers.len()).map_err(|_| LIMIT)?;
    let mut index = [0];
    let mut action = 0;
    let mut error = None;
    loop {
        match ad_bindings::ad_next_header(&mut index, count, action).unwrap() {
            0 => return Ok(headers),
            1 => (),
            2 => return Err(error.unwrap()),
            _ => unreachable!(),
        }
        let (header, value) = &mut headers[index[0] as usize];
        if value
            .as_bytes()
            .chunks(1 << 20)
            .all(|window| ad_bindings::ad_literal(window).unwrap())
        {
            action = 3;
            continue;
        }
        let mut job = [0; 5];
        let mut buf = vec![0; capacity(0, value.len())?];
        let (mut reply, mut answer) = (0, String::new());
        loop {
            action = match ad_bindings::ad_fill(
                header.as_bytes(),
                value.as_bytes(),
                seal.as_bytes(),
                reply,
                answer.as_bytes(),
                &mut job,
                &mut buf,
            ) {
                Err(ad_bindings::LaserError::OverflowTrap) => return Err(LIMIT.into()),
                other => other.unwrap(),
            };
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
                        error = Some(text);
                    } else {
                        *value = text;
                    }
                    break;
                }
                4 => buf.resize(capacity(buf.len(), 0)?, 0),
                _ => unreachable!("invalid continuation"),
            }
        }
    }
}
