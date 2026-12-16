use exact_gpu_device::*;
include!(concat!(env!("K_ABI"), "/port.rs"));

pub struct Session {
    words: Vec<u32>,
    data: Vec<u8>,
    bytes: Vec<u8>,
}
#[unsafe(no_mangle)]
pub extern "C" fn session_new(g: u32) -> *mut Session {
    let mut s = Box::new(Session {
        words: vec![0; 512],
        data: vec![],
        bytes: vec![],
    });
    assert!(ffi::rf_new(&mut s.words, g).unwrap());
    Box::into_raw(s)
}
/// # Safety
/// Consume one live session once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn session_free(s: *mut Session) {
    let mut s = unsafe { Box::from_raw(s) };
    assert!(ffi::rf_free(&mut s.words).unwrap());
}
#[cfg(debug_assertions)]
#[unsafe(no_mangle)]
pub extern "C" fn input(s: &mut Session, n: u32) -> *mut u8 {
    s.data.resize(n as usize, 0);
    assert!(ffi::rf_input(&mut s.words, &mut s.data, n).unwrap());
    s.data.as_mut_ptr()
}
#[cfg(debug_assertions)]
#[unsafe(no_mangle)]
pub extern "C" fn prepare(s: &mut Session, id: u64) -> u32 {
    loop {
        match ffi::rf_prepare(
            &mut s.words,
            &s.data,
            id,
            cfg!(target_arch = "wasm32"),
            &mut s.bytes,
        )
        .unwrap()
        {
            2 => s.words.resize(s.words.len() * 2, 0),
            3 => s.bytes.resize(512, 0),
            status => return status,
        }
    }
}
#[cfg(debug_assertions)]
#[unsafe(no_mangle)]
pub extern "C" fn finish(s: &mut Session, commit: u32) {
    ffi::rf_finish(&mut s.words, commit).unwrap();
}
#[cfg(debug_assertions)]
#[unsafe(no_mangle)]
pub extern "C" fn surface(s: &mut Session, id: u32, attached: u32) {
    while !ffi::rf_surface(&mut s.words, id, attached).unwrap() {
        s.words.resize(s.words.len() * 2, 0);
    }
}
#[cfg(debug_assertions)]
#[unsafe(no_mangle)]
pub extern "C" fn set_capabilities(s: &mut Session, bits: u32) {
    ffi::rf_caps(&mut s.words, bits).unwrap();
}
#[unsafe(no_mangle)]
pub extern "C" fn output(s: &Session) -> *const u8 {
    s.bytes.as_ptr()
}
#[unsafe(no_mangle)]
pub extern "C" fn output_len(s: &Session) -> u32 {
    ffi::rf_output(&s.words).unwrap()
}
#[unsafe(no_mangle)]
pub extern "C" fn output_arena_len(s: &Session) -> u32 {
    ffi::rf_arena(&s.words).unwrap()
}
#[unsafe(no_mangle)]
pub extern "C" fn output_staged(s: &Session) -> u32 {
    ffi::rf_staged(&s.words).unwrap()
}

fn fill(
    bytes: &mut Vec<u8>,
    kind: u32,
    mut f: impl FnMut(&mut [u8]) -> Result<u64, ffi::LaserError>,
) -> usize {
    loop {
        let n = f(bytes).unwrap();
        if n == 0 {
            let mut text = [0; 128];
            let len = ffi::rf_unknown(kind, &mut text).unwrap();
            panic!("{}", std::str::from_utf8(&text[..len as usize]).unwrap());
        }
        assert_ne!(n, u64::MAX, "recording exceeds K slice limit");
        if n == u64::MAX - 1 {
            panic!("attempt to multiply with overflow");
        }
        if n <= bytes.len() as u64 {
            return n as usize;
        }
        bytes.resize(n as usize, 0);
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn fixture(s: &mut Session, g: u32, kind: u32, k: u32) {
    fill(&mut s.bytes, kind, |d| {
        ffi::rf_fixture(&mut s.words, g, kind, k, d)
    });
}
#[unsafe(no_mangle)]
pub extern "C" fn fixture_surface(s: &mut Session, g: u32, id: u32, side: u32, slot: u32) {
    fill(&mut s.bytes, 0, |d| {
        ffi::rf_surface_frame(&mut s.words, g, id, side, slot, cfg!(debug_assertions), d)
    });
}
pub fn case(g: u32, kind: u32, k: u32) -> Frame {
    let mut bytes = vec![];
    let n = fill(&mut bytes, kind, |d| ffi::rf_case(g, kind, k, d));
    decode(&bytes[..n]).unwrap()
}
