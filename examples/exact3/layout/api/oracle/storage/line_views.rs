// FragmentArena::lines exposes the entire Rc<Vec<LineRecord>>. A second
// reader can start at zero even after the first advances and the graph
// drops its last reference. Observe the actual release queue and last drop.
use exact_layout::{Budget, FragmentArena, LayoutUnit, LineIntern, LineRecord};
use std::rc::Rc;

fn main() {
    for count in [0, 1, 8, 9, 13, 16] {
        for detached in [false, true] {
            let arena = FragmentArena::default();
            let lines = (0..count)
                .map(|i| LineRecord {
                    used: LayoutUnit::from_raw(i + 7),
                    ..LineRecord::default()
                })
                .collect();
            let mut input = LineIntern::of(lines);
            let id = loop {
                if let Some(id) = arena.poll_lines(&mut input, &mut Budget::new(1)) {
                    break id;
                }
            };
            let first = arena.lines(id);
            let mut cursor = first.iter();
            let head = cursor.next().map_or(0, |row| row.used.raw());
            if detached {
                arena.release_lines(id);
            }
            let second = first.clone();
            assert!(Rc::ptr_eq(&first, &second));
            let refs = Rc::strong_count(&second);
            if !detached {
                arena.release_lines(id);
            }
            assert!(arena.release_queue().is_empty());
            let rest: i32 = cursor.map(|row| row.used.raw()).sum();
            drop(first);
            assert_eq!(Rc::strong_count(&second), 1);
            let all: i32 = second.iter().map(|row| row.used.raw()).sum();
            let weak = Rc::downgrade(&second);
            drop(second);
            assert!(weak.upgrade().is_none() && arena.release_queue().is_empty());
            println!("{count} {} {refs} {head} {rest} {all}", u32::from(detached));
        }
    }
}
