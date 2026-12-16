pub(crate) use web_pages_k::ffi as k;
use web_pages_k::route::ffi::route_run;

pub(crate) fn text(mut f: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> String {
    let mut bytes = vec![0; 128];
    loop {
        let n = f(&mut bytes).unwrap();
        if n == -1 {
            bytes.resize(bytes.len().checked_mul(2).unwrap(), 0);
        } else {
            let len = usize::try_from(n).unwrap();
            assert!(len <= bytes.len());
            bytes.truncate(len);
            return String::from_utf8(bytes).unwrap();
        }
    }
}

pub(crate) const WIDTH: &str = "page table exceeds the u32 transport";

pub(crate) fn end(start: usize, size: usize) -> Result<u32, String> {
    start
        .checked_add(size)
        .and_then(|n| n.try_into().ok())
        .ok_or_else(|| WIDTH.to_owned())
}

pub(crate) fn pack<'a>(
    items: impl Iterator<Item = &'a str>,
) -> Result<(Vec<u8>, Vec<u32>), String> {
    let mut bytes = Vec::new();
    let mut ends = vec![0];
    for s in items {
        end(ends.len(), 1)?;
        ends.push(end(bytes.len(), s.len())?);
        bytes.extend_from_slice(s.as_bytes());
    }
    Ok((bytes, ends))
}

// The route owner supplies the typed table. K encodes the request,
// executes it and validates the completed success or error envelope.
fn route(table: Option<&[u8]>, name: &str, arg: &str) -> Result<String, String> {
    let input = text(|dst| {
        k::web_pages_request(
            table.is_some(),
            table.unwrap_or_default(),
            name.as_bytes(),
            arg.as_bytes(),
            dst,
        )
    });
    let mut size = 1024;
    loop {
        let mut out = vec![0; size];
        let mut words = vec![0; size];
        let n = route_run(input.as_bytes(), &mut out, &mut words).unwrap();
        if n > 0 {
            let mut kind = [u32::MAX];
            let value = text(|dst| k::web_pages_answer(&out[..n as usize], &mut kind, dst));
            return match kind[0] {
                0 => Ok(value),
                1 => Err(value),
                _ => unreachable!(),
            };
        }
        size = size.checked_mul(2).unwrap();
    }
}

pub(crate) fn canonical(url: &str) -> String {
    route(None, "", url).unwrap()
}

pub(crate) fn path(table: &[u8], name: &str, value: &str) -> Result<String, String> {
    route(Some(table), name, value)
}

pub(crate) fn row(tag: u32, url: &str, file: &str, independent: bool) -> serde_json::Value {
    let json = text(|dst| k::web_pages_row(tag, url.as_bytes(), file.as_bytes(), independent, dst));
    serde_json::from_str(&json).unwrap()
}
