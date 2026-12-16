// The compile helpers above come verbatim from tests/attr_cuts.rs.
#[test]
fn element_vectors() {
    for mapped in [false, true] {
        for parent in ["p", "text", "strong", "em", "column"] {
            for tag in ["strong", "em", "text"] {
                let input = format!("{parent}\n      {tag} \"Words\" color-scheme=\"dark\"");
                let errors = lower(&input, mapped).err().unwrap_or_default();
                if let Some(e) = errors.first() {
                    assert_eq!(e.id, "lower-attr-tag");
                    assert!(e.message.starts_with("`color-scheme` on an inline"));
                }
                println!("ELEMENT\t{parent}\t{tag}\t{mapped}\t{}", !errors.is_empty());
            }
        }
    }
}
