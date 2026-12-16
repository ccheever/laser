// Reconstruct real PlanErrors ONLY on the Rust reference side of this test.
fn main() {
    let show = |tag: u32, words: [u64; 9]| {
        let text = reference::rejection(tag, &words, b"terminal").to_string();
        println!("{}", serde_json::json!([tag,words,text]));
    };
    for tag in 1..=35 {
        let mut w = [0, 17, 1, 42, 9, 1, 0, 0, 0];
        match tag {
            5 => { w[3]=8<<32; w[4]=0; }
            7 | 9 => { w[3]=u64::MAX; w[4]=1<<49; }
            8 => w[3]=0,
            19 => w[3]=2,
            _ => {}
        }
        show(tag,w);
    }
    for cause in 1..=8 {
        show(15,[1, 23, 0, 0, 0, cause, 700, 2, 234]);
    }
    show(15,[1, 23, 1, 0, 0, 5, 8, 60, 78]);
    show(14,[u32::MAX as u64, 19, 0, 0, 0, 0, 0, 0, 0]);
    show(14,[u32::MAX as u64-1, 13, 0, 0, 0, 0, 0, 0, 0]);
    show(29,[0, 77, 0, 88, 999, 0, 0, 0, 0]);
}
