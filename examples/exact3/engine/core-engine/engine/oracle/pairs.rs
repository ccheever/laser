use exact_core::scene_names::{NodeNumbers, PublishedRows};
use exact_scene::{flag, Acknowledgement, Authored, Item, Kind, Node, Producer, Revision, Role, Sides, Tables};
use std::cell::RefCell;

// SCENE_BUILDERS

fn record(held: &Tables, rev: &Revision, list_parents: &[u32], mode: u32) {
    // PACK
    let numbers = NodeNumbers::default();
    let mut rows = PublishedRows::default();
    for (i, item) in held.items.iter().enumerate() {
        let id = item.node.node;
        if (mode == 2 && id == 1) || (mode == 3 && id == 100) {
            continue;
        }
        let index = if mode == 4 && id == 1 { i+1 } else { i };
        rows.insert(numbers.id(id).unwrap(), index);
    }
    let published = (mode != 0).then_some(&rows);
    let expected = exact_core_engine::collect_core_row_pairs(held, published, &numbers, list_parents, rev);
    let replies = RefCell::new(Vec::new());
    if let Some(rows) = published {
        let check = exact_scene::row_pairs::collect_indexed(held, rev, list_parents, &|id| {
            let at = numbers.id(id).and_then(|key| rows.index(key));
            replies.borrow_mut().extend([id, at.map_or(u32::MAX, |v| v as u32)]);
            at
        });
        assert_eq!(expected, check);
    }
    // ADAPTED
    let pairs: Vec<_> = expected.iter().flat_map(|p| [p.node, p.from]).collect();
    println!("{}", serde_json::json!([mode, Role::named("image").is_some(), packet, replies.into_inner(), pairs]));
}

fn main() {
    for case in 0..6 {
        let old = list_scene(1, |items, sides| vec![
            push_spacer(items, 10, 1),
            push_card_row(items, sides, 100, 1, 0),
            push_card_row(items, sides, 110, 1, 0),
        ]);
        let next = list_scene(1, |items, sides| {
            let spacer = push_spacer(items, if case == 0 {10} else {12}, 1);
            let first = match case {
                0 => push_card_row(items, sides, 100, 2, 0),
                1 => push_field_row(items, sides, 120, 1),
                2 => push_header_row(items, sides, 120, 1),
                3 => push_card_row(items, sides, 120, 1, flag::SCROLLS),
                _ => push_card_row(items, sides, 120, 1, 0),
            };
            let second = push_card_row(items, sides, if case == 5 {130} else {110}, 1, 0);
            vec![spacer, first, second]
        });
        let (held, rev) = make_delta(old, next);
        for mode in 0..5 {
            record(&held, &rev, &[1,1,77,u32::MAX], mode);
        }
        record(&held, &rev, &[], 1);
    }
}
