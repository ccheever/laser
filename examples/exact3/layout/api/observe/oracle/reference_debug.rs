
// Only the unmodified Rust harvest supplies expected Debug bytes.
pub(super) fn parent_text(parent:Option<NodeKey>)->String {format!("{parent:?}")}
pub(super) fn answer_text(answer:&ObservedAnswer)->String {format!("{answer:?}")}
