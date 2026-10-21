//! Closed surface-divergence ledger, version 2. IDs are never renumbered or reused.
//! @ref LLP 0001.002#2-lexical-structure — Rust priors get explicit Laser forms

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Divergence {
    pub id: &'static str,
    pub rust: &'static str,
    pub laser: &'static str,
    pub reason: &'static str,
}

pub const LEDGER: &[Divergence] = &[
    Divergence {
        id: "D001",
        rust: "; statement terminator",
        laser: "newline terminates; no ;",
        reason: "one spelling per construct",
    },
    Divergence {
        id: "D002",
        rust: ":: path separator",
        laser: ".",
        reason: "one path syntax for modules, types, and members",
    },
    Divergence {
        id: "D003",
        rust: "struct Name { … }",
        laser: "value type Name = { … } or object type Name = { … }",
        reason: "the sharing form is part of the declaration",
    },
    Divergence {
        id: "D004",
        rust: "&T / &mut T parameter",
        laser: "x: T (borrowed view) / inout x: T",
        reason: "borrows are second-class parameter modes",
    },
    Divergence {
        id: "D005",
        rust: "if let",
        laser: "match",
        reason: "match is the one destructuring form",
    },
    Divergence {
        id: "D006",
        rust: "use a::b::c",
        laser: "import a.b.{c}",
        reason: "one import form",
    },
    Divergence {
        id: "D007",
        rust: "fn f() -> T { expr; } trailing ;",
        laser: "last expression is the value",
        reason: "no ;",
    },
    Divergence {
        id: "D008",
        rust: "println!(…) and other macros",
        laser: "capability call (console.print)",
        reason: "no macros; I/O needs a capability",
    },
    Divergence {
        id: "D009",
        rust: "pub(crate)",
        laser: "pub or private",
        reason: "two visibilities only",
    },
    Divergence {
        id: "D010",
        rust: "mut x: T parameter",
        laser: "inout x: T",
        reason: "mutation of a caller's place is a parameter mode",
    },
    // @ref LLP 0001.018#34-functions-generics-and-dispatch — generated records are the closed-dispatch subset.
    Divergence {
        id: "D011",
        rust: "dyn Trait",
        laser: "enum or function value, or Trait.of(x) for an eligible trait",
        reason: "trait adapters are inspectable records of function values",
    },
    // @ref LLP 0001.002#83-borrows-are-second-class-the-one-rule — ordinary @p results still obey view restrictions.
    Divergence {
        id: "D012",
        rust: "'a lifetime parameter",
        laser: "@r region result, @p single-origin view result, index, handle, or scoped callback",
        reason: "no stored references",
    },
    // @ref LLP 0007#third-iteration--llp-0001019-the-six-composition-improvements — P29 adapts a receiver's eligible impl.
    Divergence {
        id: "D013",
        rust: "impl Trait for Type (user trait)",
        laser: "impl Trait for Type plus Trait.of(x) for an eligible closed adapter; derive or a function value otherwise",
        reason: "the adapter retains the receiver and forwards to its declared impl methods",
    },
    // @ref LLP 0001.018#34-functions-generics-and-dispatch — the Pilot subset converts through derived From only.
    Divergence {
        id: "D014",
        rust: "x? on a different error type with From",
        laser: "#[derive(From)] on an error enum with distinct single-payload types, or explicit conversion",
        reason: "? converts errors through derived From implementations only",
    },
    Divergence {
        id: "D015",
        rust: "loop { … } with break value",
        laser: "same",
        reason: "identical; listed so the ledger is complete for control flow",
    },
    Divergence {
        id: "D016",
        rust: "match arm Some(x) if cond =>",
        laser: "same",
        reason: "identical",
    },
    Divergence {
        id: "D017",
        rust: "let x; x = 1 deferred init",
        laser: "let x = …",
        reason: "bindings initialize at declaration",
    },
    Divergence {
        id: "D018",
        rust: "return;",
        laser: "return",
        reason: "no ;",
    },
    Divergence {
        id: "D019",
        rust: "where T: Bound clause",
        laser: "inline T: Bound",
        reason: "one bound spelling",
    },
    Divergence {
        id: "D020",
        rust: "Vec<T>",
        laser: "List<T>",
        reason: "name",
    },
    Divergence {
        id: "D021",
        rust: "String / &str",
        laser: "string",
        reason: "one string type, scalar semantics",
    },
    Divergence {
        id: "D022",
        rust: "usize",
        laser: "size",
        reason: "portable length type",
    },
    Divergence {
        id: "D023",
        rust: "HashMap with hash-order iteration",
        laser: "HashMap iterates in insertion order; Map in key order",
        reason: "no unordered iteration",
    },
    Divergence {
        id: "D024",
        rust: "Rc<RefCell<T>> / Arc<Mutex<T>>",
        laser: "object type",
        reason: "shared mutable state is the object form",
    },
    Divergence {
        id: "D025",
        rust: "Box::new(x)",
        laser: "Box.new(x)",
        reason: "associated functions use .",
    },
    Divergence {
        id: "D026",
        rust: "i32/i64 literal default",
        laser: "i53",
        reason: "JavaScript-exact default",
    },
    Divergence {
        id: "D027",
        rust: "== on a struct",
        laser: "identity on object, structural on value/frozen",
        reason: "the form decides equality",
    },
    Divergence {
        id: "D028",
        rust: "Drop / RAII close",
        laser: "using or explicit close",
        reason: "resources close exactly once, visibly",
    },
    Divergence {
        id: "D029",
        rust: "unwrap() on a discarded Result",
        laser: "let _ = … or handle it",
        reason: "discarding a Result/Option is an error",
    },
    Divergence {
        id: "D030",
        rust: "Name { field: value, ..base }",
        laser: "{ ..base, field: value }",
        reason: "record updates infer their nominal type from the base and put it first",
    },
    // @ref LLP 0001.019#3-data-shaping-two-generated-declaration-forms-and-one-derive — generated selection and conversion
    Divergence {
        id: "D031",
        rust: "hand-written impl From<A> for B selecting and renaming fields",
        laser: "value type B = A.{ field, renamed: source }",
        reason: "a projection generates its closed nominal record and From conversion",
    },
    // @ref LLP 0001.019#1-zero-copy-apis-a-view-result-with-exactly-one-origin — no lifetime parameters
    Divergence {
        id: "D032",
        rust: "-> &'a [u8] result with a lifetime parameter",
        laser: "-> []u8 @p (or @self)",
        reason: "a returned view names exactly one borrowed owner parameter",
    },
    // @ref LLP 0001.019#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types — closed adapter shape
    Divergence {
        id: "D033",
        rust: "Box<dyn Trait>",
        laser: "Trait.of(x)",
        reason: "an eligible trait generates a function record carrying receiver authority",
    },
    // @ref LLP 0001.019#2-read-only-access-a-read-mode-enforced-by-what-the-scope-touched — permission and reservation
    Divergence {
        id: "D034",
        rust: "Rc<RefCell<T>> borrowed for a read-only phase",
        laser: "read x: T or read self",
        reason: "read restricts reachable bindings and reserves each touched object for the call",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn ids_are_unique_and_complete() {
        let ids = LEDGER.iter().map(|d| d.id).collect::<BTreeSet<_>>();
        assert_eq!(ids.len(), LEDGER.len());
        assert_eq!(LEDGER.len(), 34);
        for n in 1..=34 {
            assert!(ids.contains(format!("D{n:03}").as_str()));
        }
        assert!(
            LEDGER
                .iter()
                .all(|d| !d.rust.is_empty() && !d.laser.is_empty() && !d.reason.is_empty())
        );
    }
}
