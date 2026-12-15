pub fn class(q: &Request) -> u32 {
    seam_k::seam_request_class(flags(q), q.method.as_bytes(), q.url.as_bytes()).unwrap()
}
pub fn limit(q: &Request) -> u32 {
    match q.http {
        HttpScheduling::Independent { max_response_bytes } => max_response_bytes,
        _ => 0,
    }
}
pub fn reason(words: &'static [&'static str], id: u32) -> Option<&'static str> {
    (id != 0).then(|| words[id as usize])
}
pub fn text(n: usize, write: impl FnOnce(&mut [u8]) -> Result<u32, seam_k::LaserError>) -> String {
    let mut b = vec![0; n];
    let count = write(&mut b).unwrap() as usize;
    assert!(count <= n);
    b.truncate(count);
    String::from_utf8(b).unwrap()
}
pub fn word(
    id: u32,
    write: fn(u32, &mut [u8]) -> Result<u32, seam_k::LaserError>,
    words: &'static str,
) -> &'static str {
    let mut b = [0; 32];
    let n = write(id, &mut b).unwrap() as usize;
    words
        .split_whitespace()
        .find(|s| s.as_bytes() == &b[..n])
        .unwrap()
}
pub fn protocols(q: &Request) -> Result<(), String> {
    let mut raw = Vec::new();
    let mut ends = Vec::new();
    for s in &q.protocols {
        raw.extend_from_slice(s.as_bytes());
        ends.push(table_size(raw.len()));
    }
    let status = seam_k::seam_request_socket_check(q.url.as_bytes(), &raw, &ends).unwrap();
    let i = (status >> 32) as usize;
    match status as u32 {
        0 => Ok(()),
        code @ 1..=3 => {
            let name = q.protocols[i].as_bytes();
            Err(text(96 + name.len() * 10, |dst| seam_k::seam_request_socket_error(code, name, dst)))
        }
        _ => panic!("bad protocol loan"),
    }
}

pub fn span(s: &str, v: u64) -> Option<&str> {
    (v != 0).then(|| &s[(v >> 32) as usize..][..(v & 0xffff_ffff) as usize])
}
pub fn optional(
    n: usize,
    write: impl FnOnce(&mut [u8]) -> Result<u32, seam_k::LaserError>,
) -> Option<String> {
    let mut b = vec![0; n];
    let count = write(&mut b).unwrap();
    if count == u32::MAX {
        return None;
    }
    b.truncate(count as usize);
    Some(String::from_utf8(b).unwrap())
}
pub type Cache = (Vec<u32>, Vec<u8>, [u32; 4]);
pub fn environment(
    name: &str,
    read: impl Fn(&str) -> Option<String>,
    cache: &mut Cache,
) -> Option<String> {
    let (rows, data, state) = cache;
    let mut ready = false;
    let mut v = String::new();
    loop {
        match seam_k::seam_launch_env_value(
            name.as_bytes(),
            cfg!(any(target_os = "android", target_arch = "wasm32")),
            ready,
            v.as_bytes(),
            rows,
            data,
            state,
        )
        .unwrap()
        {
            0 => return None,
            1 => {
                v = read(name).unwrap_or_default();
                ready = true;
            }
            2 => {
                return Some(
                    String::from_utf8(data[state[2] as usize..][..state[3] as usize].to_vec())
                        .unwrap(),
                )
            }
            3 => {
                rows.resize(rows.len() + 4, 0);
                data.resize(data.len() + name.len() + v.len(), 0);
            }
            _ => unreachable!(),
        }
    }
}

pub fn summary(v: &crate::Outcome) -> String {
    use crate::{Outcome, SurfaceOutcome};
    let (tag, a, n, text) = match v {
        Outcome::Storage(b) => (0, 0, b.len(), ""),
        Outcome::Surface(SurfaceOutcome::Captured(b)) => (1, 0, b.len(), ""),
        Outcome::Surface(SurfaceOutcome::Restored) => (2, 0, 0, ""),
        Outcome::Response(r) => (3, r.status as u64, r.body.len(), ""),
        Outcome::Message(m) => (
            4,
            m.coalesced as u64,
            m.binary
                .as_ref()
                .filter(|_| m.coalesced == 0)
                .map_or(m.data.len(), Vec::len),
            "",
        ),
        Outcome::Messages(ms) => (
            5,
            ms.len() as u64,
            ms.iter().map(|m| m.data.len()).sum(),
            "",
        ),
        Outcome::Closed { code, reason, .. } => (6, *code as u64, 0, reason.as_str()),
        Outcome::Failed { kind, message } => (7, *kind as u64, 0, message.as_str()),
    };
    self::text(128 + text.len(), |dst| {
        seam_k::seam_request_summary(tag, a, n as u64, text.as_bytes(), dst)
    })
}
pub fn surface(q: &Request, admitted: &str) -> Result<(), String> {
    use crate::SurfaceRequest;
    let (name, restore) = match q.surface.as_deref() {
        None => ("", false),
        Some(SurfaceRequest::Restore { name, .. }) => (name.as_str(), true),
        Some(SurfaceRequest::Capture { name }) => (name.as_str(), false),
        Some(SurfaceRequest::Canvas { .. }) => ("", false),
    };
    let mut b = vec![0; name.len() + 14];
    let status = seam_k::seam_request_surface(
        flags(q),
        q.method.as_bytes(),
        q.url.as_bytes(),
        name.as_bytes(),
        admitted.as_bytes(),
        q.grants.as_deref().unwrap_or(admitted).as_bytes(),
        q.grants.is_some(),
        restore,
        &mut b,
    )
    .unwrap();
    match status {
        1 => Err("request is not surface work".into()),
        2 => Err("surface request combines multiple host-work kinds".into()),
        _ if matches!(q.surface.as_deref(), Some(SurfaceRequest::Canvas { .. })) => {
            let Some(SurfaceRequest::Canvas { path, .. }) = q.surface.as_deref() else {
                unreachable!()
            };
            crate::canvas_capture::path_refusal(path).map_or(Ok(()), Err)
        }
        0 => Ok(()),
        3 => Err("surface request scope exceeds the app grants".into()),
        4 => Err(format!(
            "outside the app's grants ({})",
            String::from_utf8(b).unwrap().trim_end_matches('\0')
        )),
        _ => unreachable!(),
    }
}

pub fn write_tape(tape: &[u8], mode: u32) -> Option<(String, usize)> {
    let mut dst = vec![0; 64 * tape.len() + 400];
    let status =
        seam_k::seam_fetch_template_write(tape, mode, &mut vec![0; tape.len()], &mut dst).unwrap();
    if status == u64::MAX {
        return None;
    }
    dst.truncate((status & 0xffff_ffff) as usize);
    Some((String::from_utf8(dst).unwrap(), (status >> 32) as usize))
}

pub fn upload(start: bool, loaded: u64, total: u64) -> crate::Message {
    let mut bytes = [0; 96];
    let mut sizes = [0; 3];
    assert!(seam_k::seam_upload_message(start, loaded, total, &mut bytes, &mut sizes).unwrap());
    let mut src = bytes.as_slice();
    let [event, id, data] = sizes.map(|n| {
        let (s, rest) = src.split_at(n as usize);
        src = rest;
        String::from_utf8(s.to_vec()).unwrap()
    });
    crate::Message { event, id, data, ..Default::default() }
}

pub fn static_text(
    words: &'static [&'static str],
    write: impl FnOnce(&mut [u8]) -> Result<u32, seam_k::LaserError>,
) -> &'static str {
    let mut bytes = [0; 192];
    let n = write(&mut bytes).unwrap() as usize;
    words.iter().copied().find(|w| w.as_bytes() == &bytes[..n]).unwrap()
}

pub fn http_reason(preload: bool) -> &'static str {
    static_text(&["exactPreload must match ^[a-z][a-z0-9-]*$",
        "exactPrefetch requires a plain HTTP read"],
        |b| seam_k::seam_request_http_reason(preload,b))
}

pub fn offer(url: &str, names: impl IntoIterator<Item = impl Into<String>>) -> Result<Vec<String>, String> {
    let mut tape = Vec::new();
    let mut ends = Vec::new();
    for name in names {
        tape.extend(name.into().into_bytes());
        ends.push(table_size(tape.len()));
    }
    let mut bytes = vec![0; tape.len()];
    let mut offsets = vec![0; ends.len()];
    let result = seam_k::seam_request_socket_offer(url.as_bytes(), &tape, &ends, &mut bytes, &mut offsets).unwrap();
    if result != 0 {
        let i = (result >> 32) as usize;
        let begin = if i == 0 { 0 } else { ends[i-1] as usize };
        let name = &tape[begin..ends[i] as usize];
        return Err(text(96 + name.len()*10, |dst| seam_k::seam_request_socket_error(result as u32, name, dst)));
    }
    let mut p = 0;
    Ok(offsets.into_iter().map(|n| {
        let s = String::from_utf8(bytes[p..n as usize].to_vec()).unwrap();
        p = n as usize;
        s
    }).collect())
}

pub fn request_new(tag:u32,url:&str,data:&[u8],token:u64,listen:Option<crate::listen::Listen>)->Request {
    let mut f=[0;9];
    let mut tape=vec![0;url.len()+data.len()+64];
    let n=seam_k::seam_request_new(tag,url.as_bytes(),data,token,&mut f,&mut tape).unwrap() as usize;
    let text=|i:usize,j:usize|String::from_utf8(tape[i..j].to_vec()).unwrap();
    let field=|i:usize|text(f[i-1] as usize,f[i] as usize);
    let bytes=||tape[f[4] as usize..n].to_vec();
    let bits=f[5];
    Request{
        module:None,http:if bits&2048!=0{HttpScheduling::Independent{max_response_bytes:u32::try_from(f[6]).unwrap()}}else{HttpScheduling::Ordered},
        continuation:(bits&1!=0).then_some(f[8]),storage:(bits&2!=0).then(bytes),
        surface:match f[7]{
            0=>None,
            1=>Some(Box::new(crate::SurfaceRequest::Capture{name:field(4)})),
            2=>Some(Box::new(crate::SurfaceRequest::Restore{name:field(4),bytes:bytes()})),
            _=>unreachable!()
        },
        grants:None,method:text(0,f[0] as usize),url:field(1),
        headers:(bits&65536!=0).then(||(field(2),field(3))).into_iter().collect(),
        body:(bits&4096!=0).then(bytes).unwrap_or_default(),
        stream:bits&8!=0,socket:bits&16!=0,protocols:vec![],bytes:false,
        upload_progress:false,long_poll:None,timeout_ms:None,idle_timeout_ms:None,
        body_from:None,body_to:None,redirect:crate::Redirect::Follow,cache:crate::CacheMode::Unspecified,
        preload:None,prefetch:false,held:false,reach:Default::default(),
        listen:(bits&32!=0).then(||Box::new(listen.unwrap())),due_ms:None,wake_ms:None,fetch:None,
    }
}

pub fn table_size(n: usize) -> u32 {
    assert!(seam_k::seam_table_size(u64::try_from(n).unwrap()).unwrap(),
            "seam table length exceeds its u32 representation");
    u32::try_from(n).unwrap()
}

pub fn declared<'a>(plan: &'a exact_plan::Plan, source: &str) -> &'a exact_plan::FetchesRow {
    let mut names = Vec::new();
    let mut ends = Vec::new();
    for row in &plan.fetches {
        let name = plan.str(plan.sources[row.source.0 as usize].name);
        names.extend_from_slice(name.as_bytes());
        ends.push(table_size(names.len()));
    }
    let index = seam_k::seam_fetches_declared(&names, &ends, source.as_bytes()).unwrap();
    plan.fetches.get(index as usize).expect("a declared source")
}
