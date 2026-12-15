// Only the turns field is read by the three original SessionState methods.
use std::{ffi::c_void, ptr, sync::Arc};
#[path="abi/storage.rs"] mod k;
include!("original.rs");

unsafe extern "C" fn notify(ctx: *mut c_void) { *ctx.cast::<u32>() += 1; }
unsafe extern "C" fn release(ctx: *mut c_void) { *ctx.cast::<u32>() += 65536; }

fn main() {
    for code in 0u32..3u32.pow(8) {
        let mut s = Turns { turns: TurnRetention::Forgetting };
        let (mut v, mut history) = (code, 0);
        for _ in 0..8 {
            match v % 3 {
                0 => s.keep_turns(),
                1 => s.read_turns(),
                _ => s.finish_reading_turns(),
            }
            history = history * 4 + match s.turns {
                TurnRetention::Forgetting => 0,
                TurnRetention::Reading => 1,
                TurnRetention::Keeping => 2,
            };
            v /= 3;
        }
        assert_eq!(k::apple_trace_turns(code).unwrap(), history);
    }
    let mut io = WindowIo::default();
    for url in ["", "/", "a\0b", "https://example.org/é", "lab://🍎"] {
        for target in [None, Some(""), Some("a"), Some("x\0y"), Some("窗口")] {
            let intent = WindowIntent::Open {
                url: url.into(), target_id: target.map(String::from), reuse: false, issued_epoch: 1,
            };
            let (mut u, mut t) = (ptr::null(), ptr::null());
            let (mut ul, mut tl) = (0, 0);
            let original = unsafe { write_window_intent_out(&mut io, Some(intent), &mut u, &mut ul,
                &mut t, &mut tl, ptr::null_mut(), ptr::null_mut()) };
            assert_eq!(original, 1);
            assert_eq!(t.is_null(), tl == 0);
            let mut bytes = vec![0xa5; ul + tl + 1];
            let dest = &mut bytes[..ul+tl];
            let sizes = k::apple_trace_intent(url.as_bytes(), target.unwrap_or("").as_bytes(), dest).unwrap();
            assert_eq!(sizes, ul as u64 | (tl as u64) << 32);
            if ul > 0 { assert_eq!(&dest[..ul], unsafe { std::slice::from_raw_parts(u, ul) }); }
            if tl > 0 { assert_eq!(&dest[ul..], unsafe { std::slice::from_raw_parts(t, tl) }); }
            assert_eq!(bytes[ul+tl], 0xa5);
        }
    }
    for signal in [false, true] {
        for drop_fn in [false, true] {
            for n in 0..=32 {
                let mut seen = 0u32;
                let w = Arc::new(WakeBox::new(ptr::addr_of_mut!(seen).cast(),
                    signal.then_some(notify), drop_fn.then_some(release)));
                let mut copies = vec![Arc::clone(&w); n];
                while let Some(copy) = copies.pop() {
                    drop(copy);
                    assert!(seen < 65536);
                    w.call();
                }
                drop(w);
                assert_eq!(k::apple_trace_wake(signal, drop_fn, n as u32).unwrap(), seen);
            }
        }
    }
    println!("6561 25 132");
}
