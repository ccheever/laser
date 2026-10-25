use super::*;
use laser_core::{FileId, diag::Diagnostics};

fn checked(text: &str) -> (Vec<File>, Tables) {
    let mut diags = Diagnostics::new();
    let (f, _) = laser_syntax::parse_file(FileId(0), text, 0, &mut diags);
    let files = vec![f];
    let tables = laser_sema::check_package(&files, &mut diags);
    assert!(!diags.has_errors(), "{:?}", diags.items);
    (files, tables)
}
fn refuses(text: &str, code: &str) {
    let (files, tables) = checked(text);
    let ds = check(&files, &tables, "entry").err().expect("must refuse");
    assert!(ds.iter().any(|d| d.code == code), "{ds:?}");
    assert!(
        ds.iter()
            .all(|d| d.message.contains("Rewrite:") && d.message.contains("caller chain:")),
        "{ds:?}"
    );
}

#[test]
fn rejects_type_even_in_unreachable_branch() {
    refuses(
        "fn entry() {\n if false {\n let x = 1.5\n }\n}\n",
        "E_FRAGMENT_TYPE",
    );
}
#[test]
fn rejects_allocation_effect() {
    refuses("fn entry() {\n let xs = [1, 2]\n}\n", "E_FRAGMENT_EFFECT");
}
#[test]
fn rejects_construct() {
    refuses(
        "fn entry() {\n loop {\n break\n }\n}\n",
        "E_FRAGMENT_CONSTRUCT",
    );
}
#[test]
fn rejects_call_cycle() {
    refuses(
        "fn entry() { helper() }\nfn helper() { entry() }\n",
        "E_FRAGMENT_CALL",
    );
}
#[test]
fn rejects_missing_loop_bound() {
    refuses(
        "fn entry() {\n let mut i = 0\n while i < 2 {\n i += 1\n }\n}\n",
        "E_FRAGMENT_BOUND",
    );
}
#[test]
fn rejects_wrong_predicate_identity() {
    refuses(
        "#[id(\"wrong\")]\nfn digit(c: u8) -> bool { c == 48 }\nfn entry() -> bool { digit(48) }\n",
        "E_FRAGMENT_PRIMITIVE",
    );
}
#[test]
fn rejects_unlisted_builtin() {
    refuses(
        "fn entry(x: u32) -> u32 { x.popcount() }\n",
        "E_FRAGMENT_CALL",
    );
}
#[test]
fn rejects_aliasing_inout() {
    refuses(
        "fn edit(inout a: i53, inout b: i53) { a += b }\nfn entry() {\n let mut x = 0\n edit(x, x)\n}\n",
        "E_FRAGMENT_CALL",
    );
}
#[test]
fn rejects_later_read_of_reserved_root_but_accepts_earlier_snapshot() {
    refuses(
        "fn edit(inout a: i53, b: i53) { a += b }\nfn entry() {\n let mut x = 1\n edit(x, x + 1)\n}\n",
        "E_FRAGMENT_CALL",
    );
    let (files, tables) = checked(
        "fn edit(a: i53, inout b: i53) { b += a }\nfn entry() {\n let mut x = 1\n edit(x + 1, x)\n}\n",
    );
    assert!(check(&files, &tables, "entry").is_ok());
}
#[test]
fn rejects_shared_borrow_overlapping_mutable_buffer() {
    refuses(
        "fn edit(a: List<u8>, inout b: List<u8>) { b[0] = a[0] }\nfn entry(inout xs: List<u8>) { edit(xs, xs) }\n",
        "E_FRAGMENT_CALL",
    );
}
#[test]
fn collects_independent_failures_through_an_unreachable_helper() {
    let (files, tables) = checked(
        "fn helper() {\n let x = 1.5\n loop { break }\n}\nfn entry() {\n if false { helper() }\n while false { break }\n}\n",
    );
    let ds = check(&files, &tables, "entry").err().unwrap();
    for code in [
        "E_FRAGMENT_TYPE",
        "E_FRAGMENT_CONSTRUCT",
        "E_FRAGMENT_BOUND",
    ] {
        assert!(ds.iter().any(|d| d.code == code), "{ds:?}");
    }
    assert!(
        ds.iter().any(|d| d.message.contains("entry -> helper")),
        "{ds:?}"
    );
}
#[test]
fn refuses_vacuous_loop_invariant() {
    refuses(
        "fn entry() {\n let mut i = 2\n while i > 0 invariant true decreases i { i -= 1 }\n}\n",
        "E_FRAGMENT_BOUND",
    );
}
#[test]
fn checks_cold_assert_message_calls() {
    refuses(
        "fn message() -> string { \"bad\" }\nfn entry() {\n assert true, message()\n}\n",
        "E_FRAGMENT_CONSTRUCT",
    );
}
#[test]
fn lexer_closure_is_accepted() {
    let texts = [
        include_str!("../../../../showcase/lexer/fragment/lexer.lsr"),
        include_str!("../../../../showcase/lexer/fragment/scan.lsr"),
        include_str!("../../../../showcase/lexer/fragment/number.lsr"),
    ];
    let mut diags = Diagnostics::new();
    let mut files = vec![];
    let mut next = 0;
    for (i, text) in texts.iter().enumerate() {
        let (f, n) = laser_syntax::parse_file(FileId(i as u32), text, next, &mut diags);
        next = n;
        files.push(f);
    }
    let tables = laser_sema::check_package(&files, &mut diags);
    assert!(!diags.has_errors(), "{:?}", diags.items);
    let checked = check(&files, &tables, "lex_spans").unwrap_or_else(|ds| panic!("{ds:?}"));
    assert!(checked.lexer_contract().is_ok());
    let mut sources = SourceMap::new();
    for (name, text) in ["lexer.lsr", "scan.lsr", "number.lsr"].iter().zip(texts) {
        sources.add(*name, text);
    }
    let print = || {
        checked
            .print(
                &sources,
                Provenance {
                    source: "source",
                    semantics: "pending",
                    relation: "pending",
                },
            )
            .unwrap_or_else(|ds| panic!("{ds:?}"))
    };
    let first = print();
    let second = print();
    assert_eq!(first.modules, second.modules);
    assert_eq!(first.functions, 18);
    assert!(first.modules.values().all(|m| m.lines().count() <= 1500));
}

#[test]
fn rejects_shorthand_read_after_inout_reservation() {
    refuses(
        "value type Snapshot = {x: i53}\nfn edit(inout x: i53, snap: Snapshot) { x += snap.x }\nfn entry() {\n let mut x = 1\n edit(x, Snapshot{x})\n}\n",
        "E_FRAGMENT_CALL",
    );
    let (files, tables) = checked(
        "value type Snapshot = {x: i53}\nfn edit(snap: Snapshot, inout x: i53) { x += snap.x }\nfn entry() {\n let mut x = 1\n edit(Snapshot{x}, x)\n}\n",
    );
    assert!(check(&files, &tables, "entry").is_ok());
}

// These checks use the real producer, Lean elaborator and kernel. Kept opt-in
// because the normal Rust unit suite does not require a Lean installation.
// @ref LLP 0002.003#4-sequence-gates-and-cost — executable producer regression evidence
#[test]
#[ignore = "requires lake and the built FragmentV1Check module"]
fn kernel_checks_extracted_review_regressions_and_large_modules() {
    use std::{fs, path::Path, process::Command};
    fn run(text: &str, accepted: &str, kernel: bool, suffix: usize) {
        let (files, tables) = checked(text);
        let checked = check(&files, &tables, "entry").unwrap_or_else(|d| panic!("{d:?}"));
        let mut sources = SourceMap::new();
        sources.add("review.lsr", text);
        let snapshot = checked
            .print(
                &sources,
                Provenance {
                    source: "test",
                    semantics: "test",
                    relation: "test",
                },
            )
            .unwrap();
        let dir = std::env::temp_dir().join(format!(
            "laser-fragment-kernel-{}-{suffix}",
            std::process::id()
        ));
        fs::create_dir(&dir).unwrap();
        for (name, text) in &snapshot.modules {
            assert!(text.lines().count() <= 1500, "{name}");
            fs::write(dir.join(name), text).unwrap();
        }
        if !kernel {
            assert!(snapshot.modules.len() > snapshot.functions + 1);
        }
        let validator = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../validator");
        let lean = |file: &str, output: bool| {
            let mut command = Command::new("lake");
            command.args(["env", "lean", "-R"]).arg(&dir);
            if output {
                command
                    .arg("-o")
                    .arg(dir.join(file).with_extension("olean"));
            }
            let result = command
                .arg(dir.join(file))
                .env("LEAN_PATH", &dir)
                .current_dir(&validator)
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{file}: {}{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
        };
        for name in snapshot.modules.keys() {
            lean(name, true);
        }
        let check = if kernel {
            "example : accepted = true := by decide +kernel"
        } else {
            "#eval if accepted then pure () else throw (IO.userError \"producer regression\")"
        };
        let proof = format!(
            "import Program\nimport Validator.Showcase.FragmentV1Check\nset_option maxRecDepth 65536\nset_option maxHeartbeats 0\nopen Validator.Showcase.FragmentV1\ndef outcome : Outcome := match startChecked LaserFragment.program [] [] (fun _ => 0) (fun _ => false) with\n | .error e => .malformed e\n | .ok c => (run LaserFragment.program 100000 c).outcome\ndef accepted : Bool := {accepted}\n{check}\n"
        );
        fs::write(dir.join("Review.lean"), proof).unwrap();
        lean("Review.lean", false);
        fs::remove_dir_all(dir).unwrap();
    }
    let cases = [
        (
            "fn entry() -> size {\n let z: size = 0\n !z\n}\n",
            "outcome == .returned [.bits .w64 (BitVec.ofNat 64 9007199254740991)]",
        ),
        (
            "fn entry() -> i53 {\n let z: i53 = 0\n !z\n}\n",
            "outcome == .returned [.bits .w64 (BitVec.ofInt 64 (-1))]",
        ),
        (
            "fn entry() {\n let mut i: i53 = 0\n while i < 0 invariant i <= 0 decreases -1 { i += 1 }\n}\n",
            "outcome == .returned []",
        ),
        (
            "fn entry() {\n let mut i: i53 = 0\n while i < 3 invariant i <= 3 decreases 3 - i { i = 4\n break }\n}\n",
            "match outcome with | .annotationFailure .invariant _ => true | _ => false",
        ),
        (
            "fn entry() {\n for i in 0..1 invariant i < 0 decreases 1 - i {}\n}\n",
            "match outcome with | .annotationFailure .invariant _ => true | _ => false",
        ),
        (
            "fn entry() {\n for i in 0..2 invariant i < 2 decreases 1 {}\n}\n",
            "match outcome with | .annotationFailure .decrease _ => true | _ => false",
        ),
        (
            "fn entry() {\n for i in 0..1 invariant i < 1 decreases 1 - i {}\n}\n",
            "outcome == .returned []",
        ),
        (
            "fn entry() {\n for i in 1..1 invariant i < 0 decreases -1 {}\n}\n",
            "outcome == .returned []",
        ),
        (
            "fn entry() {\n let z: size = 0\n let mut i: i53 = 0\n while i < 1 invariant i <= 1 && (!z) == 9007199254740991 decreases 1 - i { i += 1 }\n}\n",
            "outcome == .returned []",
        ),
        (
            "fn entry() -> i53 {\n let mut sum = 0\n for i in 0..3 invariant i < 3 decreases 3 - i {\n if i == 1 { continue }\n sum += i\n }\n sum\n}\n",
            "outcome == .returned [.bits .w64 2]",
        ),
    ];
    let more_cases = [
        (
            "fn entry() -> i53 {\n let x: i53 = 9007199254740991\n !x\n}\n",
            "match outcome with | .guardFailure _ code => code == \"E_OVERFLOW\" | _ => false",
        ),
        (
            "fn entry() {\n let z: i53 = 0\n let mut i: i53 = 0\n while i < 1 invariant i <= 1 && (!z) == -1 decreases 1 - i { i += 1 }\n}\n",
            "outcome == .returned []",
        ),
        (
            "fn entry() {\n let mut v = 0\n for i in 0..1 invariant v == 0 decreases 1 - i { v = 1\n break }\n}\n",
            "match outcome with | .annotationFailure .invariant _ => true | _ => false",
        ),
    ];
    for (i, (source, accepted)) in cases.iter().chain(more_cases.iter()).enumerate() {
        run(source, accepted, true, i);
    }
    let stress = format!(
        "fn entry() -> i53 {{\n let mut x = 0\n{} x\n}}\n",
        " x += 1\n".repeat(600)
    );
    run(
        &stress,
        "outcome == .returned [.bits .w64 600]",
        false,
        cases.len() + more_cases.len(),
    );
}
