extern crate alloc;
extern crate self as gd_native;
pub mod walk {
    include!("walk.rs");
}
mod picker {
    include!("adapter.rs");
}
use exact_layout::*;

fn main() {
    let mut t = SimpleTree::default();
    let root = t.insert(None, BoxStyle::default());
    t.set_text(root, " ".repeat(16385) + "x");
    let mut last = root;
    for d in 0..6 {
        let child = t.insert(
            Some(last),
            BoxStyle {
                display: Display::Contents,
                ..BoxStyle::default()
            },
        );
        t.set_text(
            child,
            if d == 0 {
                " ".repeat(16385)
            } else {
                format!("row {d}")
            },
        );
        t.insert(
            Some(last),
            BoxStyle {
                display: Display::None,
                ..BoxStyle::default()
            },
        );
        t.insert(Some(last), BoxStyle::default());
        last = child;
    }
    t.insert(Some(last), BoxStyle::default());
    for mode in 0..=1 {
        let plan = walk::ffi::gd_child_walk(mode).unwrap();
        let mut a = if mode == 0 {
            BoxChildren::new(root)
        } else {
            BoxChildren::measured(root)
        };
        let mut b = picker::Walk::start(plan, root);
        let mut count = 0;
        loop {
            let next = a.step(&t);
            assert_eq!(b.step(&t), next, "child reply mismatch");
            count += 1;
            if next.is_none() {
                break;
            }
        }
        assert_eq!(b.step(&t), None);
        assert!(count > 20);
        println!("walk {mode} {count}");
    }
}
