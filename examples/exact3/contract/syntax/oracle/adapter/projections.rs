// Exercise the same public operations on the original and installed crate.
use contract_syntax::{Span, typed_event};
use std::hash::{DefaultHasher, Hash, Hasher};

fn main() {
    let spans = [
        Span::point(1, 1),
        Span::at(0, 0, 0, 0),
        Span::at(1, 1, 1, 0),
        Span::at(1, 1, 1, 1),
        Span::at(1, 1, 2, 0),
        Span::at(1, 2, 2, 0),
        Span::at(2, 1, 1, 0),
        Span::at(u32::MAX, 1234567, u32::MAX, 99),
    ];
    for a in spans {
        let mut h = DefaultHasher::new();
        a.hash(&mut h);
        println!("{a} {a:?} {a:#?} {a:x?} {a:X?} {}", h.finish());
        for b in spans {
            println!("{} {:?} {:?}", a == b, a.cmp(&b), a.partial_cmp(&b));
        }
    }
    for event in [
        "",
        "selectionchange",
        "navigate",
        "beforeinput",
        "framenavigate",
        "λ",
        "navigate\0",
        "longer than sixteen bytes",
    ] {
        for control in [
            None,
            Some("iframe"),
            Some("field"),
            Some("markdown"),
            Some("input"),
            Some(""),
        ] {
            println!("{:?}", typed_event(event, control));
        }
    }
}
