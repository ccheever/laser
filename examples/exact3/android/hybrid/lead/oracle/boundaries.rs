// Run twice against stock and twice with the runtime adapter installed.
use exact_android::fields::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn main() {
    for old in [usize::MAX - 1, usize::MAX] {
        for text in ["old", "new"] {
            let mut field = FieldReconcileState {
                live_text: "uncommitted".into(),
                last_dispatched_text: "old".into(),
                last_applied_engine_text: "remote".into(),
                pending_engine_text: Some(String::new()),
                pending_text_posts: old,
                composing: true,
                engine_edit_queued: true,
            };
            let result = catch_unwind(AssertUnwindSafe(|| field.on_user_type(text)));
            let outcome = match result {
                Ok(value) => value.to_string(),
                Err(err) => err
                    .downcast_ref::<&str>()
                    .expect("overflow panic")
                    .to_string(),
            };
            println!("{old} {text} {outcome} {field:?}");
        }
    }

    for high in [0xd800, 0xdbff] {
        for low in [None, Some(0xdc00), Some(0xdfff), Some(0xdbff), Some(0)] {
            let mut units = vec![0x800; 4095];
            units.push(high);
            units.extend(low);
            let value = decode_utf16_strict(&units);
            println!(
                "{high} {low:?} {:?}",
                value.as_deref().map(|s| (s.len(), s.chars().last()))
            );
        }
    }
    let a = "a".repeat(4095) + "🚀";
    let b = "a".repeat(4095) + "🐈";
    let mut field = FieldReconcileState::default();
    for input in [&a, &b, &b] {
        let changed = field.on_user_type(input);
        println!(
            "{changed} {} {:?}",
            field.pending_text_posts,
            field.live_text.chars().last()
        );
        assert_eq!(&field.live_text, input);
    }
    assert!(!field.on_engine_text(&a));
    assert!(!field.on_post_complete(false));
    assert!(field.on_post_complete(false));
    assert_eq!(field.live_text, a);
    println!("released {}", field.pending_text_posts);
}
