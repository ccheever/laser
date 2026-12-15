// Appended after the unmodified private tokenizer in the observer crate.
pub fn harvest() {
    use std::cell::RefCell;
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};
    let mut data = vec![];
    let mut count = 0;
    for steps in [0, 1, 253, 254, 255] {
        for text in [
            "".into(),
            "ぁxぁぁ\u{301}".into(),
            "x".repeat(255) + "ぁ",
            "🇺".repeat(256),
            "a".repeat(256) + "\u{301}",
            "\u{301}".repeat(513),
            "x".repeat(512) + "ぁ",
        ] {
            let mut w = crate::work::Work::default();
            w.can_wait_for_shaping = true;
            assert!(!w.due_chunk(steps));
            let events = RefCell::new(vec![]);
            let items = {
                let mut task = pin!(tokens(
                    &text,
                    |byte| {
                        events.borrow_mut().push(byte as u32);
                        byte % 2 == 0
                    },
                    &mut w
                ));
                loop {
                    if let Poll::Ready(items) =
                        task.as_mut().poll(&mut Context::from_waker(Waker::noop()))
                    {
                        break items;
                    }
                    events.borrow_mut().push(u32::MAX);
                }
            };
            let mut left = 1;
            while !w.due() {
                left += 1;
            }
            let events = events.into_inner();
            for n in [steps, 256 - left, text.len(), events.len(), items.len()] {
                data.extend((n as u32).to_le_bytes());
            }
            data.extend(text.as_bytes());
            for e in events {
                data.extend(e.to_le_bytes());
            }
            for (at, t) in items {
                data.extend((at as u32).to_le_bytes());
                let raw = t.ch as u32 | ((t.class as u32) << 21) | ((t.zwj_end as u32) << 27);
                data.extend(raw.to_le_bytes());
            }
            count += 1;
        }
    }
    std::fs::write("tokens.bin", data).unwrap();
    println!("tokens {count}");
}
