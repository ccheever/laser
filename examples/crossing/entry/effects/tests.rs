//! @ref LLP 0049.017.013.010#revision-before-trial
use super::{Trial, fs, ready, select};

const VALUES: &[&str] = &["--observe-values"];
const BOTH: &str = include_str!("both.lsrm");

fn denied(t: &Trial, code: &str, changes: &[(&str, &str, &str)]) {
    for &(from, to, reason) in changes {
        let bad = code.replacen(from, to, 1);
        assert_ne!(code, bad);
        let err = select(t, &bad, "bad", VALUES, false);
        assert!(err.contains(reason), "{from} -> {to}\n{err}");
    }
}

#[test]
fn one_predicate_version_per_writer() {
    if !ready() {
        return;
    }
    let t = Trial::new("predicate-version");
    t.write("deposit.lsrk", include_str!("../frames/delta.lsrk"));
    select(&t, BOTH, "both", VALUES, true);
    let aliases = BOTH
        .replace("cinc w4,w4,ne", "mov w8,#0\n\t\tcsinc w4,w4,w4,eq")
        .replace("cmp w1,#32", "subs w6,w1,#32")
        .replace("b.ne one", "b.eq done\n\t\tb one");
    select(&t, &aliases, "aliases", VALUES, true);
    let distinct = BOTH.replace("cinc w4,w4,ne", "mov w6,w4\n\t\tcsinc w4,w6,w4,eq");
    select(&t, &distinct, "distinct", VALUES, true);
    denied(
        &t,
        BOTH,
        &[
            ("cinc w4,w4,ne", "cinc w4,w4,eq", "result after"),
            ("b.ne one", "b.eq one", "remaining count"),
            ("subs w8,w7,w6", "sub w8,w7,w6", "live zero comparison"),
            (
                "cmp w1,#32",
                "cmp w1,#32\n\t\tadds w6,w1,#1",
                "live unsigned comparison",
            ),
            (
                "cmp w1,#32",
                "cmp w1,#32\n\t\tands w6,w1,w4",
                "live unsigned comparison",
            ),
            (
                "cmp w1,#32",
                "cmp w1,#32\n\t\tsubs w6,w1,w4",
                "live unsigned comparison",
            ),
            (
                "cinc w4,w4,ne",
                "cbz w6,count\n\t\tadds w8,w1,#0\n\tcount:\n\t\tcinc w4,w4,ne",
                "result after",
            ),
            ("subs w1,w1,#1", "subs w1,w1,#4096", "12-bit"),
            ("subs w8,w7,w6", "subs w8,w7,w6,lsl #1", "unshifted"),
            ("cinc w4,w4,ne", "cinc x4,w4,ne", "W register"),
            (",nzcv", "", "group refused"),
        ],
    );
}

#[test]
fn paired_selects_see_the_same_result() {
    if !ready() {
        return;
    }
    let t = Trial::new("paired-flags");
    t.write("deposit.lsrk", include_str!("../visit/repair.lsrk"));
    let code = include_str!("../values/select.lsrm").replace("cmp w8,#0", "adds w8,w8,#0");
    select(&t, &code, "paired", VALUES, true);
    let prefix = "adds w8,w8,#0";
    let short = code.replace(prefix, "subs w8,w8,#0\n\t\tb.eq use\n\tuse:");
    select(&t, &short, "two", VALUES, true);
    let mut fan = prefix.to_string();
    for k in 0..10 {
        fan.push_str(&format!("\n\t\tb.eq step{k}\n\tstep{k}:"));
    }
    let err = select(&t, &code.replace(prefix, &fan), "fan", VALUES, false);
    assert!(err.contains("1024 path steps"), "{err}");
    denied(
        &t,
        &code,
        &[
            ("adds w8,w8,#0", "adds w8,w8,#1", "value entry disagrees"),
            (
                "csel w4,w4,w11,eq",
                "csinc w4,w4,w11,eq",
                "value entry disagrees",
            ),
        ],
    );
}

#[test]
fn writes_and_final_movement_are_checked() {
    if !ready() {
        return;
    }
    let t = Trial::new("cursor-final");
    t.write("deposit.lsrk", include_str!("mark.lsrk"));
    let mark = include_str!("mark.lsrm");
    select(&t, mark, "mark", VALUES, true);
    denied(
        &t,
        mark,
        &[
            ("ldp w7,w8,[x0,#8]", "stp w7,w8,[x0,#8]", "lacks authority"),
            ("x1,x2,x3", "x1,x3", "lacks authority"),
            ("ldp w7,w8,[x0,#8]", "ldp w7,w8,[x0,#60]", "outside group"),
            ("ldp w7,w8,[x0,#8]", "ldp w7,w7,[x0,#8]", "overlapping"),
            ("ldr w7,[x0],#4", "ldr w0,[x0],#4", "overlapping"),
            ("ldr w7,[x0],#4", "ldr w7,[x0,#4]!", "outside group"),
            ("ldr w7,[x0],#4", "ldr w7,[x0],#2", "multiple of four"),
            (
                "cbz w1,done",
                "ldr w7,[x0],#4\n\t\tldr w7,[x0,#-4]!\n\t\tcbz w1,done",
                "group refused",
            ),
        ],
    );
    t.write("deposit.lsrk", include_str!("../visit/lift.lsrk"));
    let duo = include_str!("../returns/duo.lsrm")
        .replace(
            "ldr w6,[x0]\n\t\tldr w7,[x2]\n\t\tldr w10,[x0,#4]\n\t\tldr w11,[x2,#4]",
            "ldp w6,w10,[x0]\n\t\tldp w7,w11,[x2]",
        )
        .replace(
            "str w8,[x2]\n\t\tstr w9,[x0]\n\t\tstr w12,[x2,#4]\n\t\tstr w13,[x0,#4]",
            "stp w8,w12,[x2],#8\n\t\tstp w9,w13,[x0],#8",
        )
        .replace("add x0,x0,#8\n\t\tadd x2,x2,#8\n\t\t", "")
        .replace("str w9,[x0]\n", "str w9,[x0],#4\n");
    select(&t, &duo, "duo", VALUES, true);
    denied(
        &t,
        &duo,
        &[
            ("str w9,[x0],#4", "str w9,[x0],#8", "outside group"),
            ("stp w8,w12,[x2],#8", "stp w8,w12,[x2],#4", "group refused"),
            ("cmp w1,#3", "adds w6,w6,#0", "live unsigned comparison"),
        ],
    );
}

#[test]
fn both_banks_and_signed_addresses() {
    if !ready() {
        return;
    }
    let t = Trial::new("backward");
    t.write("deposit.lsrk", include_str!("../returns/undo.lsrk"));
    let code = include_str!("../returns/undo.lsrm")
        .replace(
            "ldp q0,q1,[x0]",
            "ldp q0,q1,[x0],#32\n\t\tldp q0,q1,[x0,#-32]!",
        )
        .replace("ldp q2,q3,[x2]", "ldr q2,[x2],#16\n\t\tldr q3,[x2],#-16")
        .replace("stp q0,q1,[x2]", "str q1,[x2,#16]!\n\t\tstr q0,[x2,#-16]!");
    select(&t, &code, "undo", VALUES, true);
    denied(
        &t,
        &code,
        &[
            ("#-32]!", "#-48]!", "outside group"),
            ("ldr q3,[x2],#-16", "ldr q3,[x2,#-16]!", "transition"),
            ("v1,v2,v3", "v1,v3", "lacks authority"),
            ("v0,v1,v2", "v0,v2", "lacks authority"),
            ("ldp q16,q17,[x7]", "ldp q16,q16,[x7]", "overlapping"),
        ],
    );
    let proof = fs::read_to_string(t.0.join("undo/selection.lean")).unwrap();
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t.write("Effects.lean",&(proof+r#"
namespace Laser.Entry
example : Batch.decodeItem 9 0x1a840484 = some (.plain (.pred (.inc 4 4 4 true))) := by decide +kernel
example : Batch.decodeItem 9 0x1a8704c8 = some (.plain (.pred (.inc 8 6 7 true))) := by decide +kernel
example : Batch.decodeItem 9 0x1a9f17e2 = some (.plain (.pred (.inc 2 31 31 false))) := by decide +kernel
example : Batch.decodeItem 9 0x54ffffc1 = some (.plain (.onZero false 7)) := by decide +kernel
example : ([0x6b0704c8,0x71400421,0xb8004400,0xb8002407,0x28c10401,0x28c10821,
            0x1a842484,0x9a840484].all fun w => (Batch.decodeItem 9 w).isNone) = true := by decide +kernel
def walkCells (w i n : Nat) := (Batch.Access.decode w).bind (·.positions i n)
example : walkCells 0xb8004407 0 1 = some (0,1) := by decide +kernel
example : walkCells 0x3cc10421 0 4 = some (0,4) := by decide +kernel
example : walkCells 0x3c9f0c02 4 4 = some (0,0) := by decide +kernel
example : walkCells 0xadff9484 4 8 = some (0,0) := by decide +kernel
example : walkCells 0xadff9484 3 8 = none := by decide +kernel
example : walkCells 0x28c10801 0 2 = some (0,2) := by decide +kernel
example : walkCells 0x28c10801 0 1 = none := by decide +kernel
example : Batch.Access.decode 0x29000401 =
    some ⟨false,false,1,some 1,0,.offset,0⟩ := by decide +kernel
example : (Batch.decodeItem 9 0xad400000).isNone = true := by decide +kernel
example : (Batch.decodeItem 9 0xb80047e7).isNone = true := by decide +kernel
def writable := Batch.File.mk [(0,.addr 0 true)] [] false
example : (writable.transfer 1 [0] ⟨true,false,0,none,0,.post,4⟩).isNone = true := by decide +kernel
example : (writable.transfer 2 [1] ⟨true,false,1,some 1,0,.offset,0⟩).isNone = true := by decide +kernel
def crossed (n : Nat) : Bool := Id.run do
  let some (_,s) := Local.PredicateOp.apply (.mark .minus 1 1 true 1)
    [1,64] [(1,.data (.lit n))] none | return false
  return s.borrow == some (.lit n,1) && s.zero.eval emptyInputs emptyInputs == BitVec.ofNat 32 n - 1
example : crossed 0 && crossed 1 := by decide +kernel
example : (Local.PredicateOp.increment true (.lit 7) (.lit 8) (.lit 4294967295)).eval
    emptyInputs emptyInputs = 0 := by decide +kernel
end Laser.Entry
"#));
    t.run("lean", &["-DwarningAsError=true", "Effects.lean"], true);
}
