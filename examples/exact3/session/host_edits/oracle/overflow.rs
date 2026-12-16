// Zero means absent, one means a hit, minus one means the call panicked.
pub fn trial() -> Vec<i32> {
    let row = |point| AcceptedEdit {
        point, id: "same".into(), head: Some(0), previous: None,
        source: Some(UndoEdit::Splice(SavedSplice {
            splice: SourceSplice {file:"a".into()}, LINK_FIELDS,
        })),
    };
    let journal = [row(0), row(usize::MAX)];
    let mut results = Vec::new();
    for (len,index) in [(0,usize::MAX),(2,usize::MAX),(2,usize::MAX-1),(2,0)] {
        let answer = std::panic::catch_unwind(|| argument_splice(&journal[..len],index));
        results.push(answer.map_or(-1,|hit| i32::from(hit.is_some())));
        for (entry,point) in journal.iter().zip([0,usize::MAX]) {
            assert_eq!((entry.point,entry.id.as_str(),entry.head,entry.previous),(point,"same",Some(0),None));
            assert_eq!(entry.saved().splice.file,"a");
        }
    }
    results
}
