// Included after the unchanged private selector. The standalone runner
// supplies only the five columns that selector reads.
fn input(seed: &mut u64, n: u32) -> Vec<(exact_scene::Entry, String)> {
    let mut draw = |m| {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (*seed >> 32) as u32 % m
    };
    (0..n)
        .map(|i| {
            let node = if draw(5) == 0 { 0 } else { i + 1 };
            let row = exact_scene::Entry::new(
                i as u64,
                node,
                draw(4),
                draw(n),
                0,
                1,
                draw(7) / 6,
                draw(4),
            );
            (row, String::new())
        })
        .collect()
}
fn flatten(entries: &[(exact_scene::Entry, String)]) -> Vec<u32> {
    entries
        .iter()
        .flat_map(|(e, _)| [e.node, e.outlet, e.order, e.modal_group, e.column])
        .collect()
}
#[cfg(not(bench))]
fn main() {
    let mut state = 1209;
    for i in 0..96 {
        let entries = input(&mut state, i % 16);
        let selected = match i % 4 {
            0 => None,
            1 => Some(0..0),
            2 => Some(1..5),
            _ => Some(0..u32::MAX),
        };
        let nodes = covered(entries.iter(), selected.as_ref());
        let present = selected.is_some() as u32;
        let s = selected.unwrap_or_default();
        println!(
            "[{present},{},{},{:?},{nodes:?}]",
            s.start,
            s.end,
            flatten(&entries)
        );
    }
}
