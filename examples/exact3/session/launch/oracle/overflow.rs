mod k {
    include!("session.rs");
}
mod api {
    #[derive(Default)]
    pub struct Ended {
        pub unsaved: usize,
        pub refused: usize,
        pub unconfirmed: usize,
        pub within_ms: u64,
        pub unstored_replies: usize,
        pub store_close: Option<String>,
    }
}
include!("after.rs");
include!("subtraction.rs");

fn main() {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let mut panics = 0;
    for (unsaved, refused, unconfirmed) in [(1, 2, 0), (1, 1, 1), (0, 1, 0), (1, 1, 0)] {
        let left = api::Ended {
            unsaved,
            refused,
            unconfirmed,
            within_ms: 1,
            ..Default::default()
        };
        let expected = catch_unwind(|| stock(&left));
        let got = catch_unwind(|| after_close(Ok(37), Ok(left)));
        assert_eq!(expected.is_err(), got.is_err());
        if expected.is_err() {
            panics += 1;
        } else if unsaved == 0 {
            assert_eq!(got.unwrap(), Ok((37, vec![])));
        } else if expected.unwrap() == usize::MAX {
            let msg = got.unwrap().unwrap_err();
            assert!(
                msg.contains(&format!("{} edits the app took had no answer", usize::MAX)),
                "{msg}"
            );
        }
    }
    let mut a = u64::MAX;
    let mut b = a;
    let stock = catch_unwind(AssertUnwindSafe(|| a += 1));
    let got = catch_unwind(AssertUnwindSafe(|| {
        let step = k::ses_launch_line(b, b, true, false).unwrap();
        include!("advance.rs");
        b = step.next;
    }));
    assert_eq!(stock.is_err(), got.is_err());
    assert_eq!(a, b);
    println!("{} {}", panics, got.is_err() as u32);
}
