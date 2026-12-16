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
    edits.resize_with(130, || AcceptedEdit { point: 0, source: None, id: String::new(), head: None, previous: None });
    edits.swap(0,129);
    let index = usize::MAX - 1;
    edits[129].point = index + 1;
    assert_eq!(argument_splice(&edits,index).unwrap().file, "0");
    edits[63].point = index + 1;
    assert!(argument_splice(&edits,index).is_none());
}

fn emit_links(held: &mut Held) {
    for i in 0..18 {
        let source = match i % 6 {
            0 => None,
            1 => Some(UndoEdit::Barrier),
            _ => Some(UndoEdit::Splice(SavedSplice {
                splice: SourceSplice { file: String::new(), start: 0, was: String::new(),
                    written: String::new(), after_sha256: String::new() },
                undid: if i % 6 >= 4 { held.edits.last().unwrap().head } else { None },
                argument: false,
            })),
        };
        let current = held.edits.last().and_then(|edit| edit.head);
        let inverse = match &source {
            Some(UndoEdit::Splice(s)) => s.undid,
            _ => None,
        };
        let previous = inverse.and_then(|j| held.edits[j].previous);
        let head = held.undo_head(source.as_ref());
        let tag = |p: Option<usize>| p.map_or(0, |j| j+1);
        println!("head {i} {} {} {} {} {}", tag(current), tag(previous),
            source.is_some(), inverse.is_some(), tag(head));
        held.edits.push(AcceptedEdit {
            point: i+1, source, id: i.to_string(), head, previous: current,
        });
    }
}
