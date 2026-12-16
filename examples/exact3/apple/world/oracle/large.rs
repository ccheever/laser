mod k;
include!("assembly.inc");
fn main() {
    let mut retry = Vec::new();
    let text = "x".repeat(16_777_215) + "é💡";
    aw_stash_bytes(&mut retry, text.len() as u64, &text);
    assert_eq!(retry, text.as_bytes());
    assert_eq!(
        aw_message_with("Préfixe ", &text, " 終"),
        format!("Préfixe {text} 終")
    );
    for s in [0, 1, 16_777_215, 16_777_216, 16_777_217, text.len()] {
        for t in [0, 16_777_217] {
            let a = &text.as_bytes()[..s];
            let b = &text.as_bytes()[..t];
            let mut meta = [0; 30];
            assert_eq!(
                k::aw_metadata(s as u64, t as u64, 5, 13, 3, &mut meta).unwrap(),
                30
            );
            let actual = aw_assemble(true, [&meta, a, b]);
            let mut single = vec![0; 30 + s + t];
            assert_eq!(
                k::aw_write(a, b, 5, 13, 3, &mut single).unwrap() as usize,
                single.len()
            );
            assert_eq!(actual.len(), single.len());
            assert!(actual == single);
            println!("{s}+{t} matched");
        }
    }
}
