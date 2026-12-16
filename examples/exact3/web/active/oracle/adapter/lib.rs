include!(env!("ACTIVE_BINDINGS"));

pub fn grow(n: usize) -> usize {
    assert!(n < u32::MAX as usize, "output exceeds K slice");
    n.saturating_mul(2).min(u32::MAX as usize)
}

pub fn render(mut f: impl FnMut(&mut [u8]) -> Result<i64, LaserError>) -> Result<String, i64> {
    let mut data = vec![0; 128];
    loop {
        match f(&mut data).expect("K trap") {
            -1 => data.resize(grow(data.len()), 0),
            e if e < 0 => return Err(e),
            n => return Ok(String::from_utf8(data[..n as usize].to_vec()).unwrap()),
        }
    }
}
pub fn text(f: impl FnMut(&mut [u8]) -> Result<i64, LaserError>) -> String {
    render(f).unwrap()
}
pub fn tag(name: &str) -> u32 {
    web_active_auth_source(name.as_bytes()).unwrap()
}
pub fn hook_error(e: i64, hook: &str) -> String {
    assert_eq!(e, -4);
    text(|d| web_events_hook_error(hook.as_bytes(), d))
}

pub mod page {
    include!(env!("ACTIVE_PAGE"));
}

pub mod replies {
    include!(env!("ACTIVE_REPLIES"));
}
