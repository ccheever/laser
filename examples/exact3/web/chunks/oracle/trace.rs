// Appended only to the differential binding. Record a completed ABI call,
// including domain errors, after the generated status check. Some operations
// retry a short buffer or render an additional error message.
use std::cell::Cell;
thread_local! {
    static LAST: Cell<Option<&'static str>> = const { Cell::new(None) };
    static FAULT: Cell<bool> = const { Cell::new(false) };
}
fn returned(name: &'static str, result: i64) -> i64 {
    if matches!(name, "web_chunks_error_page" | "web_chunks_message" | "web_chunks_closure_message") {
        return result;
    }
    LAST.set(Some(name));
    if !FAULT.get() { result } else if name=="web_chunks_header" { -4 } else { 0 }
}
pub fn inject_fault(on: bool) {
    FAULT.set(on);
}
pub fn took(entry: &str) -> bool {
    LAST.replace(None) == Some(entry)
}

// A paged error may be followed by one or more diagnostic fragments.
// The trace still requires a completed call for the operation itself.
pub fn page_took(entry: &str) -> bool {
    let last = LAST.replace(None);
    match entry {
        "web_inline_digest" | "web_digest" => last==Some("web_chunks_hash_page"),
        "web_build_document_csp" | "web_build_document_csp_with_connect" |
        "web_build_document_csp_v2" => last==Some("web_chunks_header"),
        "web_inline_scripts" => last==Some("web_chunks_html"),
        "web_policies" => matches!(last, Some("web_chunks_header" | "web_chunks_html")),
        _ => last==Some(entry),
    }
}
