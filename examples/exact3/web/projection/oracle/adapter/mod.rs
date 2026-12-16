pub mod raw {
    #![allow(dead_code)]
    include!(env!("BINDINGS"));
}

pub fn escape(text: &str) -> String {
    let mut buf = vec![0u8; text.len().checked_mul(6).unwrap()];
    let count = raw::web_projection_escape(&mut buf, text.as_bytes()).unwrap();
    buf.truncate(usize::try_from(count).unwrap());
    String::from_utf8(buf).unwrap()
}

pub fn record_region_link(links: &mut Vec<String>, href: &str) {
    let mut buf = vec![0u8; href.len()];
    let count = raw::web_projection_record_region_link(&mut buf, href.as_bytes()).unwrap();
    buf.truncate(usize::try_from(count).unwrap());
    if !buf.is_empty() {
        links.push(String::from_utf8(buf).unwrap());
    }
}

pub fn painted(
    sites: &[u32],
    steps: &[u64],
    nodes: &[u32],
    regions: &[u32],
    arms: &[u32],
    bindings: &[u32],
    handlers: &[u32],
    actions: &[u32],
    data: &[u8],
    derives: &[u64],
    args: &[u64],
    slots: &[u64],
    pages: &[u64],
    resources: &[u32],
) -> Result<Vec<u32>, i64> {
    let mut out = vec![0; 128];
    let mut cap = 128;
    loop {
        let mut roots = vec![0; cap];
        let mut stack = vec![0; cap];
        let mut decoded = vec![0; cap];
        let mut ranges = vec![0; cap];
        let size = raw::web_projection_painted(
            sites,
            steps,
            nodes,
            regions,
            arms,
            bindings,
            handlers,
            actions,
            data,
            derives,
            args,
            slots,
            pages,
            resources,
            &mut roots,
            &mut stack,
            &mut decoded,
            &mut ranges,
            &mut vec![0; resources.len() / 7],
            &mut out,
        )
        .unwrap();
        if size == -2 {
            cap = cap.checked_mul(2).ok_or(-1_i64)?;
            continue;
        }
        if size < 0 {
            return Err(size);
        }
        let n = usize::try_from(size).unwrap();
        if n <= out.len() {
            out.truncate(n);
            return Ok(out);
        }
        out.resize(n, 0);
    }
}
