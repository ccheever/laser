include!("reserve_vectors.rs");
include!("holder_vectors.rs");
pub(super) fn cases() {
    use super::{case, example};
    for (i, (size, n, file, at, value, previous, copied)) in [
        (7, 8, 2, 7, true, true, false),
        (262144, 1, 2, 262144, true, true, false),
        (262145, 1, 2, 262145, true, true, false),
        (524287, 1, 2, 524287, true, true, false),
        (524287, 2, 2, 524287, true, true, false),
        (40, 3, 3, 40, true, true, false),
        (40, 3, 2, 41, true, true, false),
        (40, 3, 2, 39, true, true, false),
        (40, 3, 2, 40, false, true, false),
        (40, 3, 2, 40, true, false, false),
        (40, 3, 2, 40, true, true, true),
    ]
    .into_iter()
    .enumerate()
    {
        let native = example();
        let p = native.parts.as_ref().unwrap();
        let writes = &p.writes;
        if copied {
            hold_copy(
                writes,
                2,
                0,
                Copy::Part {
                    file: 5,
                    offset: 0,
                    length: size,
                },
                previous,
            );
        } else {
            hold(writes, 2, 0, &vec![1; size as usize], previous);
        }
        let cap = writes.borrow().writes[0].bytes.capacity();
        hold(writes, file, at, &vec![2; n], value);
        let q = writes.borrow();
        let op = if q.writes.len() == 2 {
            0
        } else if q.writes[0].bytes.capacity() == SLICE as usize && cap > SLICE as usize / 2 {
            2
        } else {
            1
        };
        case("nativeworkqueue", i);
        println!("\tif sw_hold_join(file: {file}, prior: 2, at: {at}, start: 0, length: {size}, size: {n}, capacity: {cap}, value: {value}, previous: {previous}, copied: {copied})!={op}: return false");
        let initial = if copied { 0 } else { size };
        println!("\tvar s: FixedArray[u64,3]=fixed_new()\n\tif not sw_hold_charge(edit s: s.as_mut_slice(), bytes: {size}, memory: {initial}): return false\n\tif not sw_hold_charge(edit s: s.as_mut_slice(), bytes: {n}, memory: {n}): return false");
        println!(
            "\tif s[0]!={} or s[1]!={} or s[2]!={}: return false",
            q.bytes(),
            q.memory(),
            q.memory()
        );
        let w = &q.writes[0];
        let length = w.len();
        for room in [0, 1, size, size + 20] {
            println!("\tif sw_hold_take(length: {length}, room: {room}, value: {previous})!={}: return false",w.takes(room));
        }
        let take = w.takes(3);
        drop(q);
        if !copied {
            let mut queue = writes.borrow_mut();
            let count = queue.writes.len();
            queue.take_front(take);
            let mode = if queue.writes.len() == count { 1 } else { 2 };
            println!("\tif sw_hold_front(edit s: s.as_mut_slice(), size: {length}, take: {take})!={mode}: return false\n\treturn s[0]=={} and s[1]=={}",queue.bytes(),queue.memory());
        } else {
            println!("\treturn true");
        }
    }
    let native = example();
    let p = native.parts.as_ref().unwrap();
    hold(&p.writes, 3, 8, &[1; 16], true);
    for (i, (file, at, len)) in [
        (3, 8, 16),
        (2, 8, 16),
        (3, 7, 1),
        (3, 9, 16),
        (3, 9, 8),
        (3, 24, 0),
        (3, 25, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let want = if p.read_held(file, at, &mut vec![0; len]) {
            at - 8
        } else {
            u64::MAX
        };
        case("nativeworkcover", i);
        println!("\treturn sw_hold_cover(file: {file}, prior: 3, at: {at}, start: 8, length: 16, size: {len}, copied: false)=={want}");
    }
}
