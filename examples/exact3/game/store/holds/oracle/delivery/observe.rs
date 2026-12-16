#![allow(dead_code, unused_imports)]
use exact_game_data::refusal::Refusal;
include!("stock.rs");

fn main() {
    obsolete();
    for (door, reading, row) in [
        (0, true, Row::read_through),
        (0, false, Row::held_through),
        (1, false, Row::queries_through),
        (2, true, Row::read_whole),
        (3, false, Row::own_query),
        (4, false, Row::own_without),
    ] {
        for size in [0, 965, 966, 967] {
            let read = "x".repeat(size);
            let value = Refusal {
                code: CODES[row as usize],
                arguments: vec![
                    u64::MAX.into(), read.into(), 31u64.into(), "Source".into(),
                    u32::MAX.into(), 0u32.into(),
                ],
            };
            let mut len = 0;
            value.write(|v| { len += v.len(); Ok::<_, ()>(()) }).unwrap();
            last::write(&value);
            let (ptr, n) = last::raised();
            // SAFETY: the single-threaded observer reads the retained
            // static slot before the next call to write.
            let bytes = unsafe { std::slice::from_raw_parts(ptr, n) };
            print!("{door},{},{size},{len},", u32::from(reading));
            for byte in bytes {
                print!("{byte:02x}");
            }
            println!();
        }
    }
}

// The original test uses only a sentence predicate. Keep its obsolete
// inputs, and pair each with the current row and identical locations.
fn obsolete() {
    let (filter, without, pages, whole) = stale_inputs();
    for (door, row, old, phrases) in [
        (4, Row::own_without, filter, &without[..]),
        (2, Row::read_whole, pages, &whole[..]),
    ] {
        assert!(names_both(&Some(old.into()), phrases).is_err());
        let said = SAY[row as usize](7, "DerivedVal", 31, "Source", 0, 0);
        let current = if door == 4 {
            format!("{said} (the query at a.rs:1)")
        } else {
            format!("{said} (the borrow at a.rs:1 holds `Source`, and this is at a.rs:2)")
        };
        names_both(&Some(current.clone()), phrases).unwrap();
        print!("advice,{door}");
        for text in [old, &current] {
            print!(",");
            for byte in text.as_bytes() {
                print!("{byte:02x}");
            }
        }
        println!();
    }
}
