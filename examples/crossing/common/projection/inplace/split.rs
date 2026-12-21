// @ref LLP 0049.017.014#chunk-contracts
use super::{word_count, Pin, Words, REFUSED};

type Fetch = unsafe extern "C" fn(Words, Words, u64, u64, u32, *mut u64) -> u32;
extern "C" {
    fn unfolded_relay(b: Words, a: Words, id: u64, want: u64, i: u32, out: *mut u64) -> u32;
    fn spec_fetch(a: Words, b: Words, id: u64, want: u64, i: u32, out: *mut u64) -> u32;
    fn indexed_fetch(a: Words, b: Words, id: u64, want: u64, i: u32, out: *mut u64) -> u32;
    fn unfolded_swap(a: Words, b: Words, id: u64, want: u64, i: u32, out: *mut u64) -> u32;
    fn unfolded_forked(a: Words, b: Words, id: u64, want: u64, i: u32, out: *mut u64) -> u32;
    fn unfolded_fetch(a: Words, b: Words, id: u64, want: u64, i: u32, out: *mut u64) -> u32;
}

fn view(data: &[u64]) -> Words {
    Words { ptr: data.as_ptr().cast(), len: word_count(data.len()).unwrap() }
}

fn compare(a: &[u64], b: &[u64], live: u64, want: u64, index: u32, expect: u64) {
    let readers: [Fetch; 5] = [spec_fetch, indexed_fetch, unfolded_fetch, unfolded_swap, unfolded_forked];
    for fetch in readers {
        let mut out = u64::MAX;
        // Both immutable slices stay initialized and live. The reply is private.
        assert_eq!(unsafe { fetch(view(a), view(b), live, want, index, &mut out) }, 0);
        assert_eq!(out, expect);
    }
    // The outer caller accepts the reverse layout and calls the linked forked body.
    let mut out = u64::MAX;
    assert_eq!(unsafe { unfolded_relay(view(b), view(a), live, want, index, &mut out) }, 0);
    assert_eq!(out, expect);
}

pub fn read<T>(pin: &Pin<'_, T>, i: usize, expected: u64) {
    let data = pin.handle.get().words();
    assert_eq!(data.len() % 2, 0);
    let (a, b) = data.split_at(data.len() / 2);
    let swapped = if i < data.len() { i + data.len() } else { i - data.len() };
    compare(a, b, pin.number, pin.number, i.try_into().unwrap(), expected);
    compare(b, a, pin.number, pin.number, swapped.try_into().unwrap(), expected);
}

pub fn reject<T>(pin: &Pin<'_, T>, stale: u64) {
    let data = pin.handle.get().words();
    let (a, b) = data.split_at(data.len() / 2);
    for bad in [stale, 0, pin.number ^ (1 << 48)] {
        for index in [0, view(a).len] {
            compare(a, b, pin.number, bad, index, REFUSED);
        }
    }
    for index in [view(data).len, u32::MAX] {
        compare(a, b, pin.number, pin.number, index, REFUSED);
    }
}

pub fn edges() {
    // Distinct u64 values, with a repeated low half on each side.
    let left = Box::new([0x1000_0000_1234_5678_u64, 0x2000_0000_1234_5678]);
    let right = Box::new([0x3000_0000_8765_4321_u64, 0x4000_0000_8765_4321]);
    assert_ne!(left.as_ptr(), right.as_ptr());
    compare(&left[..1], &right[1..], 9, 9, 3, 0x4000_0000);
    compare(&left[..1], &left[1..], 9, 9, 3, 0x2000_0000);
    compare(&right[1..], &left[..1], 9, 9, 2, 0x1234_5678);
    let data = [11_u64 << 32 | 10, 42, 13 << 32 | 12, 15 << 32 | 14];
    let (a, b) = (&data[..1], &data[2..]);
    for (i, expect) in [10, 11, 12, 13, 14, 15, REFUSED].into_iter().enumerate() {
        compare(a, b, 5, 5, i as u32, expect);
    }
    compare(a, b, 0, 0, 2, REFUSED);
    compare(&[], b, 5, 5, 0, 12);
    compare(a, &[], 5, 5, 2, REFUSED);
    compare(&[], &[], 5, 5, 0, REFUSED);
}

// Extra layout control. Publish the same function twice into distinct
// allocations, then loan a prefix of one and the suffix of the other.
// This costs an extra complete solve. It is separate from the one-pin test.
pub fn separate<const O: bool>(issuer: &mut super::Issuer, keys: &[super::Key<'_, true>]) {
    use super::{publish, Slot};
    for (index, key) in keys.iter().enumerate() {
        let (left, right) = (Slot::new(), Slot::new());
        let p = publish::<O>(&left, key);
        let q = publish::<O>(&right, key);
        assert_ne!(p, q);
        let first = issuer.pin(&left);
        let second = issuer.pin(&right);
        let pair = issuer.issue().unwrap();
        let n = key.expected.len();
        assert!(n >= 4 && n % 2 == 0);
        let cut = n / 2 - 1;
        assert!(cut > 0 && n - cut > cut);
        let check = || {
            assert_eq!(first.handle.get().words().as_ptr(), p);
            assert_eq!(second.handle.get().words().as_ptr(), q);
            let a = &first.handle.get().words()[..cut];
            let b = &second.handle.get().words()[cut..];
            let end = 2 * n;
            for i in 0..end {
                let expected = (key.expected[i / 2] >> ((i % 2) * 32)) & 0xffff_ffff;
                compare(a, b, pair, pair, i.try_into().unwrap(), expected);
                let j = (i + end - 2 * cut) % end;
                compare(b, a, pair, pair, j.try_into().unwrap(), expected);
            }
            compare(a, b, pair, first.number, 0, REFUSED);
            compare(b, a, pair, second.number, 0, REFUSED);
            compare(a, b, pair, pair, end.try_into().unwrap(), REFUSED);
            compare(b, a, pair, pair, u32::MAX, REFUSED);
        };
        check();
        let next = &keys[(index + 1) % keys.len()];
        std::thread::scope(|scope| {
            let (publish_first, first_done) = std::sync::mpsc::sync_channel(0);
            let (resume, wait) = std::sync::mpsc::sync_channel(0);
            let (l, r) = (&left, &right);
            scope.spawn(move || {
                publish::<O>(l, next);
                publish_first.send(()).unwrap();
                wait.recv().unwrap();
                publish::<O>(r, next);
            });
            first_done.recv().unwrap();
            check();
            resume.send(()).unwrap();
        });
        drop((left, right));
        check();
        drop((first, second));
        let fresh = issuer.issue().unwrap();
        let (a, b) = key.expected.split_at(cut);
        compare(a, b, fresh, pair, 0, REFUSED);
    }
    println!("Separate publications, Ultra {O}, {} functions, both orders", keys.len());
}
