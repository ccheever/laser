use exact_layout::*;

fn main() {
    // Suspended prefix from style/tests.rs, plus both sides of each part boundary.
    for rule in [WhiteSpace::Normal, WhiteSpace::Nowrap, WhiteSpace::Pre,
                 WhiteSpace::PreWrap, WhiteSpace::PreLine, WhiteSpace::BreakSpaces] {
        let mut tree = SimpleTree::default();
        let k = tree.insert(None, BoxStyle::default());
        tree.set_text_style(k, TextStyle {white_space:rule, ..Default::default()});
        let mut cases: Vec<(usize, u8)> = vec![(0,32),(1,9),(1,10),(1,11),(1,12),(1,13),(1,32),(1,120)];
        if rule == WhiteSpace::Normal {
            cases.extend([(16383,32),(16384,10),(16385,32),(16385,120),(32769,120)]);
            let mut rng = 1248u32;
            for _ in 0..32 {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                cases.push(((rng%97+1) as usize, (rng>>25) as u8));
            }
        }
        for (n, byte) in cases {
            let mut text = vec![32;n];
            if n>0 { text[n-1]=byte; }
            tree.set_text(k,String::from_utf8(text).unwrap());
            println!("{} {n} {byte} {}", rule as u32, rendered_text(&tree,k) as u32);
        }
    }
}
