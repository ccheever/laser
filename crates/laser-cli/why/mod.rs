//! @ref LLP 0001.003#21-the-diagnostic-record — every stable code has an embedded explanation
pub const PAGES: &[(&str, &str)] = &[
    ("E_PARAMETER", include_str!("E_PARAMETER.md")),
    ("E_FRAGMENT_TYPE", include_str!("E_FRAGMENT_TYPE.md")),
    ("E_FRAGMENT_EFFECT", include_str!("E_FRAGMENT_EFFECT.md")),
    ("E_FRAGMENT_CONSTRUCT", include_str!("E_FRAGMENT_CONSTRUCT.md")),
    ("E_FRAGMENT_CALL", include_str!("E_FRAGMENT_CALL.md")),
    ("E_FRAGMENT_BOUND", include_str!("E_FRAGMENT_BOUND.md")),
    ("E_FRAGMENT_PRIMITIVE", include_str!("E_FRAGMENT_PRIMITIVE.md")),
    ("N_READ_SELF", include_str!("N_READ_SELF.md")),
    ("E_READ_WRITE", include_str!("E_READ_WRITE.md")),
    ("E_READ_ESCAPE", include_str!("E_READ_ESCAPE.md")),
    ("W_READ_REDUNDANT", include_str!("W_READ_REDUNDANT.md")),
    ("E_VIEW_ORIGIN", include_str!("E_VIEW_ORIGIN.md")),
    (
        "E_CAPTURE_AUTHORITY",
        include_str!("E_CAPTURE_AUTHORITY.md"),
    ),
    ("E_AMBIGUOUS_FROM", include_str!("E_AMBIGUOUS_FROM.md")),
    (
        "E_OBJECT_ACROSS_INSTANCE",
        include_str!("E_OBJECT_ACROSS_INSTANCE.md"),
    ),
    ("E_RESULT_DISCARDED", include_str!("E_RESULT_DISCARDED.md")),
    ("E_INFERENCE_BUDGET", include_str!("E_INFERENCE_BUDGET.md")),
    ("E_INVARIANT_FAILED", include_str!("E_INVARIANT_FAILED.md")),
    ("E_DECREASES_FAILED", include_str!("E_DECREASES_FAILED.md")),
    ("E_SPEC_RECURSION", include_str!("E_SPEC_RECURSION.md")),
    ("E_PROPERTY_FAILED", include_str!("E_PROPERTY_FAILED.md")),
    ("E_CONTRACT", include_str!("E_CONTRACT.md")),
    ("E_REFINEMENT", include_str!("E_REFINEMENT.md")),
    ("E_ASYNC_STALLED", include_str!("E_ASYNC_STALLED.md")),
    ("E_DOMAIN_INVALID", include_str!("E_DOMAIN_INVALID.md")),
    ("E_UNEXPECTED_TOKEN", include_str!("E_UNEXPECTED_TOKEN.md")),
    ("E_UNEXPECTED_EOF", include_str!("E_UNEXPECTED_EOF.md")),
    (
        "E_UNEXPECTED_CHARACTER",
        include_str!("E_UNEXPECTED_CHARACTER.md"),
    ),
    (
        "E_UNTERMINATED_STRING",
        include_str!("E_UNTERMINATED_STRING.md"),
    ),
    ("E_BAD_ESCAPE", include_str!("E_BAD_ESCAPE.md")),
    ("E_LONE_SURROGATE", include_str!("E_LONE_SURROGATE.md")),
    ("E_BAD_LITERAL", include_str!("E_BAD_LITERAL.md")),
    (
        "E_PROFILE_NOT_FIRST",
        include_str!("E_PROFILE_NOT_FIRST.md"),
    ),
    (
        "E_IDENTITY_DUPLICATE",
        include_str!("E_IDENTITY_DUPLICATE.md"),
    ),
    ("E_UNRESOLVED_NAME", include_str!("E_UNRESOLVED_NAME.md")),
    ("E_PRIVATE_ITEM", include_str!("E_PRIVATE_ITEM.md")),
    (
        "E_DUPLICATE_DEFINITION",
        include_str!("E_DUPLICATE_DEFINITION.md"),
    ),
    (
        "E_SHADOW_SAME_BLOCK",
        include_str!("E_SHADOW_SAME_BLOCK.md"),
    ),
    ("E_UNSUPPORTED", include_str!("E_UNSUPPORTED.md")),
    (
        "E_INTRINSIC_OUTSIDE_PRELUDE",
        include_str!("E_INTRINSIC_OUTSIDE_PRELUDE.md"),
    ),
    ("E_TYPE_MISMATCH", include_str!("E_TYPE_MISMATCH.md")),
    (
        "E_NONEXHAUSTIVE_MATCH",
        include_str!("E_NONEXHAUSTIVE_MATCH.md"),
    ),
    ("E_MISSING_BOUND", include_str!("E_MISSING_BOUND.md")),
    (
        "E_IMPLICIT_CONVERSION",
        include_str!("E_IMPLICIT_CONVERSION.md"),
    ),
    ("E_ARITY", include_str!("E_ARITY.md")),
    ("E_UNKNOWN_FIELD", include_str!("E_UNKNOWN_FIELD.md")),
    ("E_MISSING_FIELD", include_str!("E_MISSING_FIELD.md")),
    ("E_NOT_CALLABLE", include_str!("E_NOT_CALLABLE.md")),
    ("E_NO_METHOD", include_str!("E_NO_METHOD.md")),
    ("E_ASSIGN_IMMUTABLE", include_str!("E_ASSIGN_IMMUTABLE.md")),
    ("E_CANNOT_INFER", include_str!("E_CANNOT_INFER.md")),
    ("E_INVALID_TRY", include_str!("E_INVALID_TRY.md")),
    (
        "E_AWAIT_OUTSIDE_ASYNC",
        include_str!("E_AWAIT_OUTSIDE_ASYNC.md"),
    ),
    (
        "E_BREAK_OUTSIDE_LOOP",
        include_str!("E_BREAK_OUTSIDE_LOOP.md"),
    ),
    (
        "E_ANNOTATION_DISAGREES",
        include_str!("E_ANNOTATION_DISAGREES.md"),
    ),
    (
        "E_EFFECT_NOT_DECLARED",
        include_str!("E_EFFECT_NOT_DECLARED.md"),
    ),
    (
        "E_AMBIENT_AUTHORITY",
        include_str!("E_AMBIENT_AUTHORITY.md"),
    ),
    (
        "E_CAPABILITY_NOT_PROVIDED",
        include_str!("E_CAPABILITY_NOT_PROVIDED.md"),
    ),
    (
        "E_FORGED_CAPABILITY",
        include_str!("E_FORGED_CAPABILITY.md"),
    ),
    ("E_REGION_ESCAPE", include_str!("E_REGION_ESCAPE.md")),
    ("E_VIEW_STORED", include_str!("E_VIEW_STORED.md")),
    (
        "E_VIEW_ACROSS_AWAIT",
        include_str!("E_VIEW_ACROSS_AWAIT.md"),
    ),
    (
        "E_CLOSURE_CAPTURES_VIEW",
        include_str!("E_CLOSURE_CAPTURES_VIEW.md"),
    ),
    ("E_INOUT_OVERLAP", include_str!("E_INOUT_OVERLAP.md")),
    ("E_ACCESS_CONFLICT", include_str!("E_ACCESS_CONFLICT.md")),
    (
        "E_RESOURCE_UNCLOSED",
        include_str!("E_RESOURCE_UNCLOSED.md"),
    ),
    (
        "E_RESOURCE_IN_OBJECT",
        include_str!("E_RESOURCE_IN_OBJECT.md"),
    ),
    (
        "E_RESOURCE_IN_REGION",
        include_str!("E_RESOURCE_IN_REGION.md"),
    ),
    ("E_OBJECT_IN_FROZEN", include_str!("E_OBJECT_IN_FROZEN.md")),
    ("E_USE_AFTER_MOVE", include_str!("E_USE_AFTER_MOVE.md")),
    (
        "E_MOVE_OUT_OF_PLACE",
        include_str!("E_MOVE_OUT_OF_PLACE.md"),
    ),
    ("E_OVERFLOW", include_str!("E_OVERFLOW.md")),
    ("E_DIVIDE_BY_ZERO", include_str!("E_DIVIDE_BY_ZERO.md")),
    (
        "E_INDEX_OUT_OF_RANGE",
        include_str!("E_INDEX_OUT_OF_RANGE.md"),
    ),
    ("E_KEY_NOT_FOUND", include_str!("E_KEY_NOT_FOUND.md")),
    ("E_ITER_INVALIDATED", include_str!("E_ITER_INVALIDATED.md")),
    ("E_STACK_OVERFLOW", include_str!("E_STACK_OVERFLOW.md")),
    ("E_ASSERT_FAILED", include_str!("E_ASSERT_FAILED.md")),
    ("E_UNREACHABLE", include_str!("E_UNREACHABLE.md")),
    ("E_UNWRAP_NONE", include_str!("E_UNWRAP_NONE.md")),
    ("E_UNWRAP_ERR", include_str!("E_UNWRAP_ERR.md")),
    ("E_HOLE_REACHED", include_str!("E_HOLE_REACHED.md")),
    (
        "E_CONVERSION_FAILED",
        include_str!("E_CONVERSION_FAILED.md"),
    ),
    (
        "E_REFINEMENT_FAILED",
        include_str!("E_REFINEMENT_FAILED.md"),
    ),
    (
        "E_DOMAIN_INVALIDATED",
        include_str!("E_DOMAIN_INVALIDATED.md"),
    ),
    (
        "E_PROFILE_REQUIREMENT",
        include_str!("E_PROFILE_REQUIREMENT.md"),
    ),
    (
        "E_UNSUPPORTED_TARGET",
        include_str!("E_UNSUPPORTED_TARGET.md"),
    ),
    (
        "E_TEST_NONDET_UNDECLARED",
        include_str!("E_TEST_NONDET_UNDECLARED.md"),
    ),
    (
        "W_CONTRACT_ASSERTED_NOT_PROVED",
        include_str!("W_CONTRACT_ASSERTED_NOT_PROVED.md"),
    ),
    ("N_INCOMPLETE", include_str!("N_INCOMPLETE.md")),
];
pub fn lookup(code: &str) -> Option<&'static str> {
    PAGES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, page)| *page)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_page_is_embedded_and_every_code_has_a_file() {
        let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("why");
        let mut files = std::fs::read_dir(&directory)
            .unwrap()
            .map(Result::unwrap)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "md"))
            .map(|p| p.file_stem().unwrap().to_str().unwrap().to_string())
            .collect::<Vec<_>>();
        let mut codes = PAGES
            .iter()
            .map(|(code, text)| {
                assert!(text.lines().count() < 60, "{code}");
                assert!(directory.join(format!("{code}.md")).is_file());
                code.to_string()
            })
            .collect::<Vec<_>>();
        files.sort();
        codes.sort();
        assert_eq!(files, codes);
        codes.dedup();
        assert_eq!(codes.len(), PAGES.len());
    }
}

#[cfg(test)]
#[test]
fn every_code_literal_in_compiler_sources_has_a_page() {
    fn scan(path: &std::path::Path, missing: &mut std::collections::BTreeSet<String>) {
        let mut entries = std::fs::read_dir(path)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect::<Vec<_>>();
        entries.sort();
        for entry in entries {
            if entry.is_dir() {
                scan(&entry, missing);
            } else if entry.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&entry).unwrap();
                for part in text.split('"') {
                    if (part.starts_with("E_") || part.starts_with("W_"))
                        && part.len() > 2
                        && part
                            .bytes()
                            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
                        && lookup(part).is_none()
                    {
                        missing.insert(format!("{}: {part}", entry.display()));
                    }
                }
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let mut missing = std::collections::BTreeSet::new();
    for name in ["laser-syntax", "laser-sema", "laser-pilot", "laser-cli"] {
        scan(&root.join(name).join("src"), &mut missing);
    }
    assert!(missing.is_empty(), "missing why pages: {missing:#?}");
}

#[cfg(test)]
#[test]
fn composition_pages_have_parseable_failing_and_fixed_programs() {
    let mut failures = Vec::new();
    for code in [
        "E_READ_WRITE",
        "E_READ_ESCAPE",
        "W_READ_REDUNDANT",
        "E_VIEW_ORIGIN",
        "E_CAPTURE_AUTHORITY",
        "E_AMBIGUOUS_FROM",
        "E_OBJECT_ACROSS_INSTANCE",
    ] {
        let programs = lookup(code)
            .unwrap()
            .split("```laser\n")
            .skip(1)
            .map(|s| s.split("```").next().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(programs.len(), 2, "{code}");
        for (index, source) in programs.iter().enumerate() {
            let mut diagnostics = laser_core::diag::Diagnostics::new();
            laser_syntax::parse_file(laser_core::FileId(0), source, 0, &mut diagnostics);
            if diagnostics.has_errors() {
                failures.push(format!("{code}, program {index}: {:?}", diagnostics.items));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
