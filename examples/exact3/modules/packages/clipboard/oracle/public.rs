// Both C entry points and the typed byte API operate on identical inputs.
// JNI is simulated through the real dispatch code up to the VM request.
#![allow(dead_code)]
mod apple_writer;
mod ffi;
mod kernel;
mod sanitize;
mod writer;
use sanitize::SanitizeError;
fn grow(n: usize) -> usize {
    let next = kernel::clip_grow(n as u64).unwrap();
    assert_ne!(next, 0);
    next as usize
}
fn check(i: usize, bytes: &[u8], png: bool) {
    use exact_pkg_clipboard::ffi as stock;
    let rust = if png {
        stock::sanitize_png_bytes(bytes)
    } else {
        stock::sanitize_html_bytes(bytes)
    };
    let k = if png {
        ffi::sanitize_png_bytes(bytes)
    } else {
        ffi::sanitize_html_bytes(bytes)
    };
    let expected = rust.as_ref().map(Vec::as_slice).map_err(|s| *s as i32);
    assert_eq!(
        k.as_ref().map(Vec::as_slice).map_err(|s| *s as i32),
        expected,
        "byte API {i} {bytes:?}"
    );
    let (action, reply) = ffi::vm_probe(bytes, png);
    let want = match expected {
        Ok(_) => 5u64 << 32,
        Err(e) => (6u64 << 32) | e as u64,
    };
    assert_eq!(action, want, "VM action {i} {bytes:?}");
    assert_eq!(reply.as_deref(), expected.ok(), "VM bytes {i} {bytes:?}");
    let mut out = ffi::ExactClipboardBuffer {
        ptr: std::ptr::null_mut(),
        len: 0,
    };
    let call = if png {
        ffi::exact_clipboard_sanitize_png
    } else {
        ffi::exact_clipboard_sanitize_html
    };
    // Both buffers live until after comparison and only the returned Box is freed.
    unsafe {
        let status = call(bytes.as_ptr(), bytes.len(), &mut out);
        assert_eq!(
            status,
            expected.err().unwrap_or(0),
            "C status {i} {bytes:?}"
        );
        match expected {
            Ok(v) => {
                assert!(!out.ptr.is_null(), "C output {i} {bytes:?}");
                assert_eq!(out.len, v.len(), "C length {i} {bytes:?}");
                assert_eq!(
                    std::slice::from_raw_parts(out.ptr, out.len),
                    v,
                    "C bytes {i} {bytes:?}"
                );
            }
            Err(_) => assert!(out.ptr.is_null() && out.len == 0, "C refusal {i} {bytes:?}"),
        }
        ffi::exact_clipboard_buffer_free(&mut out);
        assert!(out.ptr.is_null() && out.len == 0, "C free {i} {bytes:?}");
    }
}
// The pinned Apple module is target-gated. Its UTF-8 conversion precedes
// the public serial writer, which can be exercised on every host.
fn write(
    i: usize,
    bytes: &[u8],
    stock: &mut exact_pkg_clipboard::writer::ClipboardWriter,
    w: *mut writer::ClipboardWriter,
) {
    let fg = i % 8 != 0;
    let expected = std::str::from_utf8(bytes)
        .ok()
        .and_then(|s| stock.begin(s, fg));
    let mut id = u64::MAX;
    unsafe {
        let ok =
            apple_writer::exact_clipboard_writer_begin(w, bytes.as_ptr(), bytes.len(), fg, &mut id);
        assert_eq!(ok, expected.is_some(), "writer {i} {bytes:?}");
        assert_eq!(id, expected.unwrap_or(u64::MAX), "writer id {i} {bytes:?}");
        if let Some(request) = expected {
            let success = i % 3 != 0;
            assert_eq!(
                apple_writer::exact_clipboard_writer_finish(w, request, success),
                stock.finish(request, success),
                "finish {i} {bytes:?}"
            );
        }
    }
}
mod cases {
    include!("generator.inc");
    pub fn run() {
        let mut rng = Rng(SEED);
        let mut s = String::new();
        let mut b = Vec::new();
        let mut n = 0u64;
        use exact_pkg_clipboard::writer::{ClipboardWriter, Target};
        let target = if cfg!(target_os = "macos") {
            Target::Macos
        } else {
            Target::Ios
        };
        for session in 1..=1000 {
            let w = super::apple_writer::exact_clipboard_writer_open(session, 1, true);
            assert!(!w.is_null());
            let mut rust = ClipboardWriter::open(session, 1, target, true).unwrap();
            for _ in 0..1000 {
                let i = n as usize;
                markup(&mut rng, i, &mut s);
                super::check(i, s.as_bytes(), false);
                super::write(i, s.as_bytes(), &mut rust, w);
                b.clear();
                b.extend(s.as_bytes());
                b.insert(rng.next() % (b.len() + 1), 0xff);
                super::check(i, &b, false);
                super::write(i, &b, &mut rust, w);
                image(&mut rng, i, &mut b);
                super::check(i, &b, true);
                n += 1;
            }
            unsafe { super::apple_writer::exact_clipboard_writer_close(w) }
        }
        println!(
            "{}",
            serde_json::json!({"seed":SEED,"html":n,"invalid_utf8":n,"png":n,"writer":n,"writer_invalid_utf8":n})
        );
    }
}
fn main() {
    cases::run()
}
