//! @ref LLP 0049.012.009#revision — the image, source proof and
//! observation all have to agree. No test executes a changed image.
use super::{Trial, build, fs};

fn check(t: &Trial, out: &str, demand: Option<&str>) -> String {
    let mut args = vec![
        "--prove-asm",
        "--symbol-prefix",
        "fold_",
        "--codegen-group",
        "entry,words",
        "--value-result",
        "entry.tally,entry.cleared,words.empty",
        "--value-calls",
        "--emit-caller",
        "entry.tally",
        "--require-loop-words",
        "entry.value_tally=words.joined",
        "--unroll-loop",
        "entry.tally=4+count",
    ];
    if let Some(spec) = demand {
        args.extend(["--require-linked-fold", spec]);
    }
    build(t, out, &args)
}

#[test]
fn connect_actual_words_and_turn_without_changing_the_archive() {
    let t = Trial::new("fold-linked");
    let read = include_str!("../../../../examples/crossing/boundaries/reference/empty/read.lsrk");
    let tally = include_str!("../../../../examples/crossing/boundaries/extent/tally.lsrk");
    t.write("entry.lsrk", &format!("{read}{tally}"));
    t.write(
        "words.lsrk",
        include_str!("../../../../examples/crossing/boundaries/observations/words.lsrk"),
    );
    let mismatch = build(
        &t,
        "fail",
        &[
            "--prove-asm",
            "--codegen-group",
            "entry,words",
            "--value-result",
            "entry.tally,entry.cleared,words.empty",
            "--value-calls",
            "--emit-caller",
            "entry.tally",
            "--require-loop-words",
            "entry.value_cleared=words.joined",
            "--unroll-loop",
            "entry.tally=4+count",
            "--require-linked-fold",
            "zero=trial",
        ],
    );
    assert!(
        mismatch.contains("--require-loop-words entry.value_tally="),
        "{mismatch}"
    );
    let plain = check(&t, "plain", None);
    assert!(!plain.contains("linked_fold"));
    t.write(
        "main.c",
        r#"
#include "entry.h"
#include <assert.h>
int main(void) {
    uint64_t xs[4*33]={0};
    uint64_t expected=0;
    for(unsigned n=0;n<=33;n++) {
        if(n) {
            if(n%3) xs[4*n-1]=n;
            else expected++;
        }
        fold_k_pair_tally r=fold_value_tally((LaserSliceU64){xs,4*n});
        assert(!r.status && r.value==expected);
    }
}
"#,
    );
    t.run(
        "clang",
        &["-O3", "-Iplain", "main.c", "plain/lib.a", "-o", "trial"],
        true,
    );
    let claim = check(&t, "bound", Some("zero=trial"));
    for field in [
        r#""entry_check":"Fold.checked""#,
        r#""value":"Fold.folded""#,
        r#""window":"Fold.Image.transfer_window""#,
        r#""range":"Fold.Image.no_wrap""#,
        r#""observation":"zero""#,
        r#""linked_verified":false"#,
        r#""checker_soundness_proved":false"#,
    ] {
        assert!(claim.contains(field), "{field}");
    }
    assert_eq!(
        fs::read(t.0.join("plain/lib.a")).unwrap(),
        fs::read(t.0.join("bound/lib.a")).unwrap()
    );
    t.run("./trial", &[], true);
    let wrong = check(&t, "fail", Some("raw=trial"));
    assert!(
        wrong.contains("Lean rejected") || wrong.contains("inconclusive"),
        "{wrong}"
    );
    // Change all occurrences of this packet in a non-executed copy.
    let mut bytes = fs::read(t.0.join("trial")).unwrap();
    let packet = [0xad400400u32, 0x4ea11c02, 0x6e303842, 0x0e023c40]
        .map(u32::to_le_bytes)
        .concat();
    let hits = bytes
        .windows(packet.len())
        .enumerate()
        .filter_map(|(i, s)| (s == packet).then_some(i))
        .collect::<Vec<_>>();
    assert!(hits.len() >= 5);
    for i in hits {
        bytes[i] ^= 1;
    }
    fs::write(t.0.join("changed"), bytes).unwrap();
    assert!(check(&t, "fail", Some("zero=changed")).contains("differs from object"));
    assert!(check(&t, "fail", Some("zero=plain/lib.a")).contains("executable entry"));
}
