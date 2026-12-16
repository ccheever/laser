// The pinned room policy and string methods run separately from the generated
// adapter. Compare the allocation as well as the public frame and error.
#[derive(Debug)]
enum RuntimeFault {
    MemoryLimitExceeded { limit_bytes: usize },
}
#[derive(Debug)]
enum ReplyDecodeErr {
    Fault(RuntimeFault),
}
include!("writer.rs");
mod shipping {
    include!(env!("SHIPPING"));
}
mod k {
    include!("binding.rs");
}
thread_local! {
    static CHANGE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static WRITES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
fn intercept(dst: &mut [u8]) {
    WRITES.set(WRITES.get() + 1);
    if CHANGE.get() {
        dst[0] = 9;
    }
}

type Outcome = Result<(), usize>;
fn result(value: Result<(), ReplyDecodeErr>) -> Outcome {
    value.map_err(
        |ReplyDecodeErr::Fault(RuntimeFault::MemoryLimitExceeded { limit_bytes })| limit_bytes,
    )
}

mod adapted {
    use super::{ReplyDecodeErr, RuntimeFault};
    include!("writer_k.rs");
    mod strings {
        include!("client.rs");
    }
    // The audit seed calls K on a throwaway writer and publishes shipping Rust.
    mod reference {
        include!("stock.rs");
    }
    pub(super) fn write(
        raw: &[u8],
        wide: bool,
        prefix: &[u8],
        limit: usize,
        loan: Option<usize>,
    ) -> (super::Outcome, Vec<u8>) {
        let mut w = ReplyWriter::new(limit);
        w.out.extend_from_slice(prefix);
        let answer = if let Some(bytes) = loan {
            let mark = w.out.len();
            w.out.resize(mark + bytes, 0xa5);
            w.commit_text(raw, wide, mark)
        } else if wide {
            w.write_utf16(raw)
        } else {
            w.write_latin1(raw)
        };
        (super::result(answer), w.out)
    }
}

fn stock(raw: &[u8], wide: bool, prefix: &[u8], limit: usize) -> (Outcome, Vec<u8>) {
    let mut w = ReplyWriter::new(limit);
    w.out.extend_from_slice(prefix);
    let answer = if wide {
        w.write_utf16(raw)
    } else {
        w.write_latin1(raw)
    };
    (result(answer), w.out)
}

#[test]
fn reservation_boundary() {
    let mut cases = 0;
    for n in [48, 64, 129] {
        let raw = [233, 0].repeat(n);
        let exact = 2 * n + 5;
        let bound = 3 * n + 5;
        for prefix in [&[][..], &[3, 1, 4][..]] {
            for left in [exact - 1, exact, exact + 1, bound - 1, bound, bound + 1] {
                let limit = prefix.len() + left;
                let expected = stock(&raw, true, prefix, limit);
                let actual = adapted::write(&raw, true, prefix, limit, None);
                assert_eq!(actual, expected);
                assert_eq!(
                    actual.1.capacity(),
                    expected.1.capacity(),
                    "X1 reservation n={n} left={left}"
                );
                cases += 1;
            }
        }
    }
    println!("IBX_X1 {cases}");
}

#[test]
fn destination_clamp() {
    let mut cases = 0;
    for wide in [false, true] {
        let raw = if wide {
            [233, 0].repeat(40)
        } else {
            vec![233; 40]
        };
        let prefix = &[3, 1, 4];
        let exact = 85;
        for (budget, loan) in [
            (84, 130),
            (85, 130),
            (86, 130),
            (130, 84),
            (130, 85),
            (130, 86),
            (85, 85),
        ] {
            // Stock receives the tighter physical or logical capacity.
            // A physical shortage is published with the caller's logical limit.
            let limit = prefix.len() + budget;
            let (answer, bytes) = stock(&raw, wide, prefix, prefix.len() + budget.min(loan));
            let expected = (answer.map_err(|_| limit), bytes);
            let actual = adapted::write(&raw, wide, prefix, limit, Some(loan));
            assert_eq!(
                actual, expected,
                "X6 clamp budget={budget} loan={loan} wide={wide}"
            );
            assert_eq!(actual.0.is_ok(), budget.min(loan) >= exact);
            cases += 1;
        }
    }
    println!("IBX_X6 {cases}");
}

fn publication(wide: bool) {
    let raw = if wide { vec![233, 0] } else { vec![233] };
    let mut expected = stock(&raw, wide, &[3], 64);
    CHANGE.set(true);
    WRITES.set(0);
    let actual = adapted::write(&raw, wide, &[3], 64, None);
    CHANGE.set(false);
    assert_eq!(WRITES.get(), 1, "writer skipped");
    expected.1[1] = 9;
    assert_eq!(actual, expected, "discarded native writer answer");
}
