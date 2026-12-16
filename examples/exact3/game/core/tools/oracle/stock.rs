use exact_game_core::{Difference,Section};

fn clip(a: &str,b: &str) {
    let d=Difference::at(Section::Arguments,a,b);
    println!("clip\t{a}\t{b}\t{}\t{}",d.a,d.b);
}
fn main() {
    clip("","");
    clip("1","2");
    clip("3","4");
    clip("present","absent");
    clip("differs","differs");
    for n in [63,64,65,767,768,769,832,1600] {
        let prefix="a".repeat(n);
        clip(&prefix, &prefix);
        if n==769 { clip(&prefix,&prefix[..768]); }
        clip(&prefix, &format!("{prefix}é{}", "β".repeat(400)));
    }
    let mut seed=57u32;
    for _ in 0..5 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let prefix="🐝".repeat((seed%300) as usize);
        clip(&format!("{prefix}🐢{}","🪷".repeat(300)),&format!("{prefix}🐠"));
    }
}
