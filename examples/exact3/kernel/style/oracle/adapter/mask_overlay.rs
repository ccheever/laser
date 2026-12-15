// Keep the entire unmodified result in schema.rs for byte comparison.
// Compile a second copy with the six runtime implementations replaced.
fn ks_overlay(code: &[u8]) -> String {
    let mut text = std::str::from_utf8(code).unwrap().to_owned();
    for (name, after) in [
        ("apply_patch", "    /// Reset every row"),
        ("clear", "    /// Copy the rows"),
        ("cleared_mask", "    /// Decode a masked patch"),
        ("clear_authored", "    /// Encode this patch"),
    ] {
        let at = text.find(&format!("    pub fn {name}(")).unwrap();
        let before = text[..at].rfind("    ///").unwrap();
        let end = at + text[at..].find(after).unwrap();
        text.replace_range(before..end, "");
    }
    bind_transfer(&mut text);
    let start = text.rfind("    /// Rows in `patch`").unwrap();
    let stop = start + text[start..].find("    /// Decode a masked patch").unwrap();
    text.replace_range(start..stop, "");
    text.push_str(include_str!("diff_adapter.inc"));
    text.push_str(include_str!("mask_adapter.inc"));
    text
}
// The K-generated assignments are typed Rust projections. Replace the
// generated selection and order with K's runtime list of requested IDs.
fn bind_transfer(text: &mut String) {
    let start = text
        .rfind("    pub fn copy_rows(&mut self, from: &StyleProps")
        .unwrap();
    let stop = start + text[start..].find("    /// Rows in `patch`").unwrap();
    let mut arms = String::new();
    let mut block = "";
    let mut count = 0;
    for line in text[start..stop].lines().map(str::trim) {
        if line.starts_with("if mask.intersects(StyleMask::rare()") {
            block = "rare.";
        }
        if line.starts_with("if mask.intersects(StyleMask::cold()") {
            block = "cold.";
        }
        if line == "}" {
            block = "";
        }
        if let Some(test) = line.strip_prefix("if mask.has(") {
            let (id, body) = test.split_once(") ").unwrap();
            let mut action = body.to_owned();
            if !block.is_empty() {
                action = action
                    .replace("to.", &format!("self.{block}"))
                    .replace("from.", &format!("from.{block}"));
            }
            arms.push_str(&format!("{id} => {action},\n"));
            count += 1;
        }
    }
    assert_eq!(count, 256);
    let method = include_str!("transfer_adapter.inc").replace("/* fields */", &arms);
    text.replace_range(start..stop, &method);
}
