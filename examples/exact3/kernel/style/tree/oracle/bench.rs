include!("tree_reference.inc");
use std::{hint::black_box, time::Instant};

fn chain(ops: &[StyleOp]) -> u64 {
    let mut tree = StyleTree::new();
    tree.apply(black_box(ops)).unwrap();
    let copy = tree.clone();
    let mut total = 0;
    for n in copy.preorder_nodes() {
        let id = StyleId::TextColor;
        let ColorValue::Fixed(Color(raw)) = n.text_color() else { panic!() };
        let copied = black_box(n.computed_style(StyleMask::of(id)));
        assert!(copied.mask.has(id));
        assert_eq!(copied.text_color, ColorValue::Fixed(Color(raw)));
        total += u64::from(raw) + u64::from(n.source_of(id).unwrap()) + u64::from(n.says(id));
    }
    total
}

fn main() {
    let mut ops = vec![operation(0, 1, 0, &[])];
    let mut style = StyleProps::default();
    style.mask.set(StyleId::TextColor);
    style.written.set(StyleId::TextColor);
    style.text_color = ColorValue::Fixed(Color(0x12345678));
    ops.push(StyleOp::SetStyle { id: 1, patch: Box::new(style) });
    for i in 2..=32 {
        ops.push(operation(0, i, 1, &[]));
        ops.push(operation(3, i-1, 0, &[i]));
    }
    ops.push(operation(4, 1, 0, &[]));
    for _ in 0..50 {
        assert_eq!(chain(&ops), 32 * (0x12345678 + 2));
    }
    let start = Instant::now();
    let sum: u64 = (0..1000).map(|_| black_box(chain(&ops))).sum();
    println!("{} {sum}", start.elapsed().as_nanos());
}
