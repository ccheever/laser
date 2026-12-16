fn response_bytes(cap: usize, mut call: impl FnMut(&mut [u8]) -> i64) -> Vec<u8> {
    let mut d = vec![0; cap];
    loop {
        let n = call(&mut d);
        if n == -1 {
            d.resize(2 * d.len(), 0);
            continue;
        }
        d.truncate(n.try_into().unwrap());
        return d;
    }
}

fn inject_reload(body: &[u8], revision: &str) -> Vec<u8> {
    response_bytes(body.len() + revision.len() + 192, |d| {
        k::xcli_reload(body, revision.as_bytes(), d).unwrap()
    })
}
fn render_error_page(message: &str) -> String {
    String::from_utf8(response_bytes(message.len() + 384, |d| {
        k::xcli_error_page(message.as_bytes(), d).unwrap()
    }))
    .unwrap()
}
fn content_type_for(path: &Path) -> u32 {
    k::xcli_mime(path.extension().unwrap_or_default().as_encoded_bytes()).unwrap()
}
fn send_response(
    stream: &mut impl Write,
    status: u16,
    kind: u32,
    body: &[u8],
    location: Option<&str>,
    head: bool,
) {
    let loc = location.unwrap_or_default().as_bytes();
    let header = response_bytes(224 + loc.len(), |d| {
        k::xcli_http_header(
            status.into(),
            kind,
            body.len() as u64,
            location.is_some(),
            loc,
            d,
        )
        .unwrap()
    });
    let mut step = 0;
    loop {
        step = k::xcli_http_send(step, head).unwrap();
        match step {
            1 => {
                let _ = stream.write_all(&header);
            }
            2 => {
                let _ = stream.write_all(body);
            }
            3 => {
                let _ = stream.flush();
            }
            0 => return,
            _ => unreachable!(),
        }
    }
}
