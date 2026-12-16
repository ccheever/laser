// Also run as a child of hosts::undo against the real AcceptedEdit.
fn emit_heads() {
    let mut edits = Vec::new();
    let mut seed = 17u32;
    for i in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let point = if i < 3 { i + 1 } else { (seed % 9) as usize + 1 };
        let source = match i % 4 {
            0 | 1 => Some(UndoEdit::Splice(SavedSplice {
                splice: SourceSplice { file: i.to_string(), start: 0, was: String::new(),
                    written: String::new(), after_sha256: String::new() },
                undid: None,
                argument: i % 4 == 0,
            })),
            2 => Some(UndoEdit::Barrier),
            _ => None,
        };
        edits.push(AcceptedEdit { point, source, id: i.to_string(), head: None, previous: None });
    }
    for n in [0, 1, 2, 3, 16] {
        for index in 0..10 {
            let answer = argument_splice(&edits[..n], index)
                .map_or(0, |s| s.file.parse::<usize>().unwrap()+1);
            println!("lookup {n} {index} {answer}");
        }
    }
    for row in &edits {
        let arg = matches!(&row.source, Some(UndoEdit::Splice(saved)) if saved.argument);
        println!("row {} {}", row.point, u32::from(arg));
    }
}
