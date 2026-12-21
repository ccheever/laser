// @ref LLP 0049.017.014#chunk-contracts
#![feature(allocator_ext)]

mod slot;
use slot::{Check, Failure, Slot, Status};

// Either one-word encoding is a valid answer to this synthetic request.
// Validation alone cannot enforce identity of an acknowledged retry.
struct Either;

impl Check for Either {
    fn words(&self) -> usize {
        1
    }

    fn accepts(&self, data: &[u64]) -> bool {
        matches!(data, [41] | [42])
    }
}

fn test<const ULTRA: bool>(value: u64, other: u64) {
    let key = Either;
    assert!(key.accepts(&[value]) && key.accepts(&[other]) && value != other);
    let root = Slot::<_, ULTRA>::new();
    let first = root.issue(&key, 2).unwrap();
    let retry = |word| {
        first.prepare(|_, data| {
            data[0] = word;
            Status { exit: 0, passes: 1 }
        }).unwrap().publish()
    };
    let owner = retry(value).unwrap();
    let weak = owner.weak();
    let address = owner.get().words().as_ptr();
    let unchanged = || {
        let now = root.acquire().unwrap();
        assert!(now.same(&owner));
        let s = now.get();
        assert!(std::ptr::eq(s.key, &key));
        assert_eq!((s.ticket, s.generation, s.passes), (1, 1, 1));
        assert_eq!(s.words().as_ptr(), address);
        assert_eq!(s.words(), &[value]);
    };
    assert!(owner.same(&retry(value).unwrap()));
    assert!(matches!(retry(other), Err(Failure::Refused)));
    unchanged();

    // The same payload and same count must now fail on latest alone.
    let next = root.issue(&key, 2).unwrap();
    assert!(matches!(retry(value), Err(Failure::Refused)));
    unchanged();
    let new_owner = next.prepare(|_, data| {
        data[0] = other;
        Status { exit: 0, passes: 1 }
    }).unwrap().publish().unwrap();
    assert_eq!(new_owner.get().words(), &[other]);
    assert_eq!(new_owner.get().generation, 2);
    assert!(!new_owner.same(&owner));
    drop(owner);
    assert!(weak.upgrade().is_none());
}

fn main() {
    for (x, y) in [(41, 42), (42, 41)] {
        test::<true>(x, y);
        test::<false>(x, y);
    }
    println!("Two valid payloads and pending successor, Ultra and Rust gates, both orders");
}
