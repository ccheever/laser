#![allow(dead_code)]
include!(concat!(env!("RUST_TREE"), "/android/shell/src/input.rs"));
pub fn emit() {
    let mut moves = Moves::default();
    println!("pub fn test_ash_links() -> bool:\n\tvar links: FixedArray[u32, 131]=fixed_new()");
    use Slot::*;
    let actions = [
        (0, First),
        (31, First),
        (0, Keep),
        (31, Keep),
        (0, Replace),
        (4, First),
        (31, Merge),
        (4, Keep),
        (0, Merge),
        (4, Merge),
        (31, Replace),
        (0, Replace),
    ];
    for (i, (id, slot)) in actions.into_iter().enumerate() {
        let sample = PointerSample {
            id: id as i32,
            phase: Phase::Move,
            at_ns: i as u64,
            x_px: i as f32,
            y_px: 5.,
            density: 1.,
            primary: false,
        };
        moves.append(id, sample, slot);
        let code = slot as u32;
        println!("\tif ash_append(edit links: links.as_mut_slice(), id: {id}, slot: {code})!={code} or links[1]!={}: return false",moves.len);
        let mut slot = moves.tail;
        let mut cell = 0;
        for event in moves.newest_first() {
            let index = slot.unwrap();
            let entry = moves.entry(index).unwrap();
            assert_eq!(event, Input::Pointer(entry.sample));
            println!(
                "\tif ash_previous(links: links.as_slice(), cell: {cell})!={}: return false",
                index + 1
            );
            cell = index + 1;
            slot = entry.previous;
        }
        println!("\tif ash_previous(links: links.as_slice(), cell: {cell})!=0: return false");
    }
    let inputs = Inputs::default();
    for slot in [First, Keep, Replace, Merge] {
        for n in 0..=2 {
            let mut spare = n;
            let answer = inputs
                .fit(slot, &mut spare)
                .map_or(4, |s| s as usize + 8 * (n - spare));
            println!(
                "\tif ash_fit(slot: {}, spare: {n})!={answer}: return false",
                slot as usize
            );
        }
    }
    println!("\treturn true");
}
