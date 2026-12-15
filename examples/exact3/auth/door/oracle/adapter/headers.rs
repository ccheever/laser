use exact_auth_oauth::AuthError;

const WINDOW: usize = 1 << 20;
fn window(bytes: &[u8], offset: u64) -> &[u8] {
    let rest = &bytes[usize::try_from(offset).unwrap()..];
    &rest[..rest.len().min(WINDOW)]
}
fn offset(n: u64) -> usize {
    usize::try_from(n).unwrap()
}

pub fn fill(
    mut headers: Vec<(String, String)>,
    seal: &str,
    granted: impl Fn(&str) -> bool,
    mut read: impl FnMut(&str) -> Result<Option<String>, AuthError>,
) -> Result<Vec<(String, String)>, String> {
    let count = u64::try_from(headers.len()).unwrap();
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
        let (header, value) = &mut headers[offset(index[0])];
        let mut job = [0u64; 10];
        let mut text = [0; 64];
        let mut draft = String::new();
        let mut answer = String::new();
        let mut reply = 0;
        let (mut part, mut peer): (&[u8], &[u8]) = (&[], &[]);
        loop {
            let op = ad_bindings::ad_expand(
                &mut job,
                value.len().try_into().unwrap(),
                seal.len().try_into().unwrap(),
                answer.len().try_into().unwrap(),
                reply,
                part,
                peer,
                &mut text,
            )
            .unwrap();
            part = &[];
            peer = &[];
            reply = 0;
            let name = || &value[offset(job[3])..offset(job[4])];
            match op {
                1 | 4 => {
                    part = window(value.as_bytes(), job[1]);
                    reply = u32::from(ad_bindings::ad_literal(part).unwrap());
                }
                2 | 8 => {
                    draft.reserve_exact(offset(job[8]) - draft.len());
                    draft.push_str(if op == 2 {
                        &value[offset(job[2])..offset(job[1])]
                    } else {
                        &answer
                    });
                    assert_eq!(draft.len(), offset(job[9]));
                }
                3 => {
                    peer = window(seal.as_bytes(), job[5]);
                    part = &window(value.as_bytes(), job[1])[..peer.len()];
                }
                5 => reply = u32::from(granted(name())),
                6 => {
                    (reply, answer) = match read(name()) {
                        Ok(None) => (0, String::new()),
                        Ok(Some(text)) => (1, text),
                        Err(error) => (2, error.to_string()),
                    }
                }
                7 => part = window(answer.as_bytes(), job[5]),
                9 => {
                    *value = draft;
                    action = 3;
                    break;
                }
                10 => draft.clear(),
                11 => draft.push_str(std::str::from_utf8(&text[..offset(job[2])]).unwrap()),
                12 => draft.push_str(name()),
                13 => draft.push_str(header),
                14 => draft.push_str(&answer),
                15 => {
                    error = Some(draft);
                    action = 5;
                    break;
                }
                16 => {
                    action = 3;
                    break;
                }
                _ => unreachable!("invalid header continuation"),
            }
        }
    }
}
