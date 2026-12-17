//! @ref LLP 0049.012.008#revision — operator, loop and provider
//! identities are all material. An observed result never hides failure.
use super::{Trial, build, fs};

const READ: &str =
    include_str!("../../../../examples/crossing/boundaries/reference/empty/read.lsrk");
const WORDS: &str =
    include_str!("../../../../examples/crossing/boundaries/observations/words.lsrk");
const TALLY: &str = include_str!("../../../../examples/crossing/boundaries/extent/tally.lsrk");

fn project(label: &str) -> Trial {
    let t = Trial::new(label);
    t.write("words.lsrk", WORDS);
    t.write("entry.lsrk", &format!("{READ}{TALLY}"));
    t
}

fn ask(t: &Trial, dir: &str, plan: &str, query: &str) -> String {
    build(
        t,
        dir,
        &[
            "--prove-asm",
            "--symbol-prefix",
            "step_",
            "--codegen-group",
            "entry,words",
            "--value-result",
            "entry.tally,entry.cleared,words.empty",
            "--value-calls",
            "--emit-caller",
            "entry.tally",
            "--require-loop-words",
            query,
            "--unroll-loop",
            plan,
        ],
    )
}

const QUERY: &str = "entry.value_tally=words.joined";
const SPLIT: &str = "entry.tally=4+count";

#[test]
fn guards_and_first_failing_call_survive_all_copies_and_cleanup() {
    let t = project("step-split");
    t.write(
        "entry.lsrk",
        &format!("{READ}{TALLY}").replace("count:u64=0", "count:u64=11"),
    );
    let report = ask(&t, "out", SPLIT, QUERY);
    for item in [
        r#""law":"additive""#,
        r#""trace":"schedule_trace""#,
        r#""cleanup_kind":"cycle""#,
    ] {
        assert!(report.contains(item), "{item}");
    }
    let lean = fs::read_to_string(t.0.join("out/caller.lean")).unwrap();
    for name in [
        "additive",
        "schedule_eq",
        "schedule_portable",
        "schedule_guard",
        "schedule_trace",
    ] {
        assert!(lean.contains(&format!("#print axioms {name}")));
    }
    // Instrument the actual generated C call sites, separate from
    // testing the original archives in the live-vector trial.
    let c = fs::read_to_string(t.0.join("out/entry.c")).unwrap();
    let call = "= step_value_cleared(";
    assert_eq!(c.matches(call).count(), 5);
    let helper = "static uint32_t step_k_local_result_tally(";
    let (prefix, body) = c.split_once(helper).unwrap();
    let code = format!(
        "{prefix}{}{helper}{}{}",
        PROBE,
        body.replace(call, "= probe("),
        CHECK
    );
    t.write("probe.c", &code);
    t.run(
        "clang",
        &[
            "-O3",
            "-std=c11",
            "-Iout",
            "probe.c",
            "out/words.c",
            "-o",
            "probe",
        ],
        true,
    );
    t.run("./probe", &[], true);
}

const PROBE: &str = r#"
#include <assert.h>
static uint32_t calls, fail_at;
static uint64_t term(unsigned i) {return UINT64_MAX - 7u*i;}
static step_k_pair_cleared probe(LaserSliceU64 xs) {
    unsigned i=calls++;
    assert(i<=fail_at && xs.len==4 && xs.ptr[0]==i);
    return (step_k_pair_cleared){i==fail_at?i+10u:0u,term(i)};
}
"#;
const CHECK: &str = r#"
int main(void) {
    uint64_t data[4*33]={0};
    for(unsigned i=0;i<33;i++) data[4*i]=i;
    for(unsigned n=0;n<=33;n++) {
        uint64_t expected=11;
        for(unsigned i=0;i<n;i++) expected+=term(i);
        for(fail_at=0;fail_at<=n;fail_at++) {
            calls=0;
            step_k_pair_tally r=step_value_tally((LaserSliceU64){data,4*n});
            assert(calls==(fail_at<n?fail_at+1:n));
            assert(r.status==(fail_at<n?fail_at+10u:0u));
            assert(r.value==(fail_at<n?0:expected));
        }
    }
    calls=0;
    step_k_pair_tally bad=step_value_tally((LaserSliceU64){data,19});
    assert(!calls && bad.status==4 && !bad.value);
}
"#;

#[test]
fn reject_unknown_loops_unsupported_splits_and_unrelated_matching_words() {
    let t = project("step-refuse");
    for spec in [
        "entry.tally=0",
        "entry.tally=04",
        "entry.tally=9",
        "entry.tally=4+missing",
        "entry.tally=4+count+count",
        "entry.tally=1+count",
        "entry.cleared=4",
        "entry.absent=4",
    ] {
        let err = ask(&t, "fail", spec, QUERY);
        assert!(err.contains("--unroll-loop"), "{err}");
    }
    let s = format!("{READ}{TALLY}");
    for extra in ["let old=count", "count=count+%1"] {
        let source = s.replace("let row=", &format!("{extra}\n    let row="));
        t.write("entry.lsrk", &source);
        assert!(ask(&t, "fail", SPLIT, QUERY).contains("--unroll-loop"));
    }
    t.write("entry.lsrk", &s);
    let err = ask(&t, "fail", SPLIT, &format!("{QUERY}@1"));
    assert!(err.contains("exceeds 1"), "{err}");
    let other = WORDS
        .split_once("pub fn empty")
        .unwrap()
        .0
        .replace("joined", "duplicate");
    t.write("words.lsrk", &format!("{other}{WORDS}"));
    let err = ask(&t, "fail", SPLIT, "entry.value_tally=words.duplicate");
    assert!(err.contains("provider must be used"), "{err}");
}

#[test]
fn ordered_group_keeps_noncommuting_updates() {
    let t = project("step-order");
    let src = format!("{READ}{TALLY}").replace(
        "count=count+%cleared",
        "count=count+%count\n    count=count+%cleared",
    );
    t.write("entry.lsrk", &src);
    assert!(ask(&t, "fail", SPLIT, QUERY).contains("--unroll-loop"));
    let report = ask(&t, "out", "entry.tally=4", QUERY);
    assert!(report.contains(r#""partial":null"#));
    t.write(
        "test.c",
        r#"
#include "entry.h"
#include <assert.h>
int main(void){
    uint64_t rows[4*19]={0}, v=0;
    for(int i=0;i<19;i++) {
        rows[4*i+2]=(i*i+1)%5;
        v=2*v+(rows[4*i+2]==0);
        step_k_pair_tally r=step_value_tally((LaserSliceU64){rows,4u*(i+1)});
        assert(!r.status && r.value==v);
    }
}
"#,
    );
    t.run(
        "clang",
        &["-O3", "-Iout", "test.c", "out/lib.a", "-o", "test"],
        true,
    );
    t.run("./test", &[], true);
}

#[test]
fn same_schedule_on_population_count() {
    let t = Trial::new("step-popcount");
    t.write(
        "words.lsrk",
        include_str!("../../../../examples/crossing/boundaries/batch/words.lsrk"),
    );
    t.write(
        "entry.lsrk",
        include_str!("../../../../examples/crossing/boundaries/batch/read.lsrk"),
    );
    let report = build(
        &t,
        "out",
        &[
            "--prove-asm",
            "--symbol-prefix",
            "pop_",
            "--asm-only",
            "words.count",
            "--codegen-group",
            "entry,words",
            "--value-result",
            "entry.batch,entry.score,words.length",
            "--value-calls",
            "--emit-caller",
            "entry.batch",
            "--require-loop-words",
            "entry.value_batch=words.count",
            "--unroll-loop",
            "entry.batch=4+total",
        ],
    );
    assert!(report.contains(r#""c_copies_per_loop_site":5"#));
    t.write(
        "count.c",
        r#"
#include "entry.h"
#include <assert.h>
int main(void) {
    uint64_t data[4*65], want=0;
    for(unsigned i=0;i<4*65;i++) {
        data[i]=UINT64_C(0x9e3779b97f4a7c15)*(i+1u);
        want+=__builtin_popcountll(data[i]);
        pop_k_pair_batch p=pop_value_batch((LaserSliceU64){data,i+1});
        if(i%4==3) assert(!p.status && p.value==want);
        else assert(p.status==4 && !p.value);
    }
}
"#,
    );
    t.run(
        "clang",
        &["-O3", "-Iout", "count.c", "out/lib.a", "-o", "count"],
        true,
    );
    t.run("./count", &[], true);
}

#[test]
fn two_sites_preserve_first_failure_and_do_not_finish_the_row() {
    let t = project("step-two-sites");
    let first = "\npub fn first(data:Slice[u64])->u64:\n  facets no_gc, fuel\n  certify no_alloc\n  requires data.len==4\n  return 3\n";
    let text = format!("{READ}{first}{TALLY}").replace(
        "count=count+%cleared(data:row)",
        "let x=first(data:row)\n    let y=cleared(data:row)\n    let v=x+%y\n    count=count+%v",
    );
    t.write("entry.lsrk", &text);
    build(
        &t,
        "out",
        &[
            "--prove-asm",
            "--symbol-prefix",
            "step_",
            "--codegen-group",
            "entry,words",
            "--value-result",
            "entry.tally,entry.first,entry.cleared,words.empty",
            "--value-calls",
            "--emit-caller",
            "entry.tally",
            "--require-loop-words",
            QUERY,
            "--unroll-loop",
            "entry.tally=2+count",
        ],
    );
    let c = fs::read_to_string(t.0.join("out/entry.c")).unwrap();
    let helper = "static uint32_t step_k_local_result_tally(";
    let (prefix, body) = c.split_once(helper).unwrap();
    for name in ["first", "cleared"] {
        assert_eq!(body.matches(&format!("= step_value_{name}(")).count(), 3);
    }
    let code = body
        .replace("= step_value_first(", "= before(")
        .replace("= step_value_cleared(", "= after(");
    t.write("probe.c", &format!("{prefix}{BEFORE}{helper}{code}{AFTER}"));
    t.run(
        "clang",
        &[
            "-O3",
            "-std=c11",
            "-Iout",
            "probe.c",
            "out/words.c",
            "-o",
            "probe",
        ],
        true,
    );
    t.run("./probe", &[], true);
}

const BEFORE: &str = r#"
#include <assert.h>
static unsigned at, fail;
static unsigned call(LaserSliceU64 xs,unsigned site) {
    unsigned i=at++;
    assert(i<=fail && (i%2)==site && xs.len==4 && xs.ptr[0]==i/2);
    return i==fail?100+i:0;
}
static step_k_pair_first before(LaserSliceU64 xs) {
    return (step_k_pair_first){call(xs,0),3};
}
static step_k_pair_cleared after(LaserSliceU64 xs) {
    return (step_k_pair_cleared){call(xs,1),5};
}
"#;
const AFTER: &str = r#"
int main(void) {
    uint64_t data[4*33]={0};
    for(unsigned i=0;i<33;i++) data[4*i]=i;
    for(unsigned n=0;n<=33;n++) {
        for(fail=0;fail<=2*n;fail++) {
            at=0;
            step_k_pair_tally r=step_value_tally((LaserSliceU64){data,4*n});
            assert(at==(fail<2*n?fail+1:2*n));
            assert(r.status==(fail<2*n?100+fail:0));
            assert(r.value==(fail<2*n?0:8*n));
        }
    }
}
"#;
