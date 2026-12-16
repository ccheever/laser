// Exercise the exact published adapters against ordinary Rust values.
// There is no Android, Cargo or device dependency in this comparison.
mod ah_k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
mod visits {
    include!("../../navigation/oracle/adapter/visits.rs");
}
mod error {
    include!("../../shared/oracle/diagnostic.rs");
}
mod frame {
    use crate::ah_k as k;
    include!("../../shared/oracle/buffer.rs");
    pub fn overwrite(frame: &mut Frame, bytes: &[u8], split: usize) {
        frame.clear();
        frame.extend(&bytes[..split]);
        frame.extend(&bytes[split..]);
    }
}

fn main() {
    use ah_k as k;
    let count: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut state = 0x5c78a402ca32f5acu64;
    let mut visits = visits::PoppedVisits::default();
    let mut error = error::Diagnostic::default();
    let mut frame = frame::Frame::new();
    let mut dir = [0; 3];
    let mut roots = [0; 8];
    let mut stack = [0; 16];
    let mut depth = [0];
    let mut pending = [0; 16];
    let mut queued = [0];
    let mut previous = None;
    for i in 0..count {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let n = (state % 9) as usize;
        let ids = [state, u64::MAX, 0, 1 << 63, state, state >> 32, 0, 1];
        visits.publish(&ids[..n]);
        assert_eq!(visits.view(), &ids[..n], "visits {i}");

        let bytes = state.to_le_bytes();
        frame::overwrite(&mut frame, &bytes[..n], i % (n + 1));
        assert_eq!(&frame[..], &bytes[..n], "frame {i}");
        let msg = String::from_utf8_lossy(&bytes[..n]);
        error.set(0, 0, &msg, "");
        assert_eq!(&*error, msg.as_ref(), "message {i}");

        let keys = ids.map(|v| v as u32);
        let changed = previous.as_deref() != Some(&keys[..n]);
        let rc = k::ah_retained_update(&mut dir, &mut roots, 0, &keys[..n]).unwrap();
        assert_eq!(rc, changed as u64, "update {i}");
        assert_eq!(k::ah_flight_roots(&dir, 8), Ok(n != 0), "presence {i}");
        assert_eq!(&roots[..n], &keys[..n], "root order {i}");
        previous = Some(keys[..n].to_vec());

        let draft: [u32; 16] =
            std::array::from_fn(|j| if j % 2 == 0 { j as u32 } else { keys[j / 2] });
        let kept = 2 * n;
        assert_eq!(
            k::ah_modal_publish(&mut depth, &mut stack, &draft, (16 - kept) as u32),
            Ok(kept as u64),
            "stack {i}"
        );
        assert_eq!(k::ah_modal_view(depth[0], 16), Ok(kept as u32));
        assert_eq!(&stack[..kept], &draft[..kept]);
        for j in 0..n {
            assert_eq!(
                k::ah_invoker_defer(&mut queued, &mut pending, keys[j], j as u32),
                Ok(0)
            );
        }
        assert_eq!(k::ah_invoker_view(queued[0], 16), Ok(kept as u32));
        assert_eq!(k::ah_invoker_detach(&mut queued, 16), Ok(kept as u32));
        assert_eq!(k::ah_invoker_view(queued[0], 16), Ok(0));
        for j in 0..n {
            assert_eq!(pending[2 * j..2 * j + 2], [keys[j], j as u32], "queue {i}");
        }
    }
    // Capacity requests must not publish a partial result.
    let mut old = [5, 6];
    let mut used = [2];
    assert_eq!(
        k::ah_popped_publish(&mut used, &mut old, &[8, 9, 10]),
        Ok(3)
    );
    assert_eq!((used, old), ([2], [5, 6]));
    assert_eq!(k::ah_popped_view(u32::MAX, u32::MAX, u32::MAX), Ok(0));
    assert_eq!(k::ah_popped_view(2, 1, 0), Ok(u64::MAX));
    assert_eq!(k::ah_modal_view(u32::MAX, u32::MAX), Ok(u32::MAX));
    assert_eq!(k::ah_invoker_view(u32::MAX, u32::MAX), Ok(u32::MAX));
    assert_eq!(k::ah_buffer_view(&[1, 2, 1], 2, 0), Ok(u64::MAX));
    println!("{count}");
}
