// Public API trace for the free list. The operand of a removal is
// the insertion number, independent of the slot selected by the tree.
use exact_layout::{BoxStyle, LayoutTree, SimpleTree};

fn main() {
    let mut tree = SimpleTree::default();
    let mut keys = Vec::new();
    for op in [0, 0, 0, 0, 2, 1, 4, 0, 0, 3, 5, 0, 0, 6, 8, 0, 0, 0, 0, 9, 0, 10, 0] {
        let key = if op == 0 {
            let k = tree.insert(None, BoxStyle::default());
            keys.push(k);
            k
        } else {
            let k = keys[op - 1];
            tree.remove(k);
            k
        };
        let mut live = 0u32;
        for (i, &k) in keys.iter().enumerate() {
            live |= u32::from(tree.contains(k)) << i;
        }
        println!("{op} {} {} {live}", key.index, key.generation);
    }
}
