//! @ref LLP 0049.016.007#revision — select a calling convention and
//! compare trap behavior before checking whether a call disappeared.
use super::{Trial, build, fs};

const CLIENT: &str = r#"from "words.lsrk" import length

pub fn value_measure(data:Slice[u64])->u64:
  facets no_gc, fuel
  certify no_alloc
  return length(data:)

pub fn score(data:Slice[u64],bias:u64)->u64:
  facets no_gc, fuel
  certify no_alloc
  let first=value_measure(data:)
  let second=value_measure(data:data.tail(4))
  return (first+%second)+%bias

pub fn cold(data:Slice[u64])->u64:
  facets no_gc, fuel
  certify no_alloc
  return length(data:)
"#;

#[test]
fn explicit_value_convention_across_a_chain_with_repeated_ibex_calls() {
    let t = Trial::new("routed-count");
    t.write(
        "words.lsrk",
        include_str!("../../../../examples/ibex3/bytecode/words.lsrk"),
    );
    t.write("entry.lsrk", CLIENT);
    let args = [
        "--prove-asm",
        "--asm-only",
        "words.count",
        "--codegen-group",
        "words,entry",
        "--value-calls",
        "--value-result",
        "entry.score,entry.value_measure,words.length,entry.cold",
        "--inline-edge",
        "value:entry.score=value:entry.value_measure,value:entry.value_measure=value:words.length",
        "--require-object-leaf",
        "entry.value_score,entry.value_value_measure",
    ];
    let report = build(&t, "chosen", &args);
    assert!(report.contains(r#""callee":"entry.value_measure","value_assignments":2"#));
    assert!(report.contains(r#""callee":"words.length","value_assignments":1"#));
    let src = fs::read_to_string(t.0.join("chosen/entry.c")).unwrap();
    assert_eq!(src.matches("[[clang::always_inline]]").count(), 3);
    for line in src
        .lines()
        .filter(|s| s.contains("[[clang::always_inline]]"))
    {
        assert!(
            line.contains(" _pair_") && line.contains(" = laser_value_"),
            "{line}"
        );
    }
    assert!(
        !src.split_once("laser_k_local_result_cold(")
            .unwrap()
            .1
            .contains("always_inline")
    );
    t.write(
        "client.c",
        r#"#include "entry.h"
#include <assert.h>
int main(void) {
    uint64_t w[32], first=0, total=0;
    for (unsigned i=0;i<32;i++) {
        w[i]=UINT64_C(0x1234ff00a55a7)*i;
        if(i<8) total+=__builtin_popcountll(w[i]);
        if(i==3) first=total;
    }
    for(unsigned i=0;i<=32;i++) {
        LaserSliceU64 s={w,i};
        uint64_t slot=42;
        uint32_t status=laser_score(s, UINT64_MAX, &slot);
        laser_k_pair_score val=laser_value_score(s, UINT64_MAX);
        assert(val.status==status);
        if(i<8) assert(status && slot==42 && !val.value);
        else assert(!status && slot==total-1 && val.value==slot);
        laser_k_pair_cold other=laser_value_cold(s);
        laser_k_pair_value_measure one=laser_value_value_measure(s);
        assert(one.status==other.status && one.value==other.value);
        if(i<4) assert(one.status && !one.value);
        else assert(!one.status && one.value==first);
    }
}"#,
    );
    t.run(
        "clang",
        &[
            "-O2",
            "-Ichosen",
            "client.c",
            "chosen/lib.a",
            "-o",
            "client",
        ],
        true,
    );
    t.run("./client", &[], true);
    #[cfg(target_os = "macos")]
    {
        let mut demand = args.to_vec();
        demand.extend(["--require-linked-entries", "client"]);
        let linked = build(&t, "linked", &demand);
        assert!(linked.contains(r#""symbol":"_laser_value_value_measure""#));
        assert!(linked.contains(r#""symbol":"_laser_value_score""#));
    }
    for (i, arg, msg) in [
        (
            11,
            "entry.score,entry.value_value_measure",
            "public caller entry.value_score",
        ),
        (
            11,
            "entry.value_score",
            "public caller entry.value_value_measure",
        ),
        (
            9,
            "value:entry.score=entry.value_measure",
            "same convention",
        ),
        (
            9,
            "value:entry.score=value:words.length",
            "no emitted value call",
        ),
        (7, "entry.score,words.length", "needs --value-result"),
    ] {
        let mut bad = args;
        bad[i] = arg;
        let err = build(&t, "fail", &bad);
        assert!(err.contains(msg), "{err}");
    }
    t.write(
        "entry.lsrk",
        &format!("{CLIENT}\npub fn value_score()->u32:\n  facets no_gc\n  return 0\n"),
    );
    let err = build(&t, "fail", &args);
    assert!(err.contains("name collision"), "{err}");
}

#[test]
fn inner_demand_in_a_public_bitmap_wrapper() {
    let t = Trial::new("local-cycle");
    let worker = include_str!("../../../../examples/crossing/bitmap/wide/tile.lsrk");
    let scan = include_str!("../../../../examples/crossing/bitmap/wide/dual.in");
    t.write(
        "tile.lsrk",
        &format!("{}{scan}", worker.split_once("pub fn scan(").unwrap().0),
    );
    t.write(
        "entry.lsrk",
        include_str!("../../../../examples/crossing/bitmap/wide/pixels.lsrk"),
    );
    let args = [
        "--prove-asm",
        "--asm-only",
        "tile.pair,tile.odd,tile.total",
        "--codegen-group",
        "tile,entry",
        "--value-result",
        "entry.different,tile.scan",
        "--value-calls",
        "--inline-edge",
        "value:entry.different=value:tile.scan",
        "--require-loop-words",
        "entry.value_different=tile.pair+tile.pair@inner:41",
    ];
    let report = build(&t, "scan", &args);
    assert!(report.contains(r#""inner":{"instructions":41,"limit":41,"#));
    assert!(report.contains(r#""instructions":63,"limit":null,"byte_offsets":"#));
    assert_eq!(
        report
            .matches(r#""provider":"tile.pair","byte_offset":"#)
            .count(),
        2
    );
    for (spec, why) in [
        (
            "entry.value_different=tile.pair+tile.pair@inner:40",
            "inner loop has 41 instructions",
        ),
        (
            "entry.value_different=tile.pair+tile.pair@56",
            "straight-line cycle",
        ),
        ("entry.value_different=tile.pair@inner:41", "extra at byte"),
    ] {
        let mut bad = args;
        bad[11] = spec;
        let err = build(&t, "fail", &bad);
        assert!(err.contains(why), "{err}");
    }
}

#[test]
fn one_packet_inside_a_batched_ibex_count() {
    let t = Trial::new("window-count");
    t.write(
        "words.lsrk",
        include_str!("../../../../examples/ibex3/bytecode/words.lsrk"),
    );
    t.write(
        "entry.lsrk",
        r#"from "words.lsrk" import length

pub fn chunk(data:Slice[u64])->u64:
  facets no_gc, fuel
  certify no_alloc
  var i:u32=0
  var answer:u64=0
  while data.len-i>=4:
    invariant i<=data.len
    var n=data.len-i
    if n>64: n=64
    let window=data.tail(i).take(n)
    var group:u64=0
    for j in blocks(window.len,4):
      group=group+%length(data:window.tail(j).take(4))
    answer=answer^group
    i=i+%n
  return answer
"#,
    );
    let args = [
        "--prove-asm",
        "--asm-only",
        "words.count",
        "--codegen-group",
        "words,entry",
        "--value-result",
        "entry.chunk,words.length",
        "--value-calls",
        "--inline-edge",
        "value:entry.chunk=value:words.length",
        "--require-loop-words",
        "entry.value_chunk=words.count@inner:12",
        "--symbol-prefix",
        "batch_",
    ];
    let result = build(&t, "batch", &args);
    assert!(result.contains(r#""inner":{"instructions":11,"limit":12"#));
    assert!(result.contains(r#""instructions":23,"limit":null"#));
    t.write(
        "count.c",
        r#"#include "entry.h"
#include <assert.h>
int main(void) {
    uint64_t data[260];
    for(unsigned i=0;i<260;i++) data[i]=~(UINT64_C(0xb14ec831)*i);
    for(unsigned n=0;n<=260;n++) {
        uint64_t want=0;
        for(unsigned i=0;i<n;i+=64) {
            uint64_t sum=0;
            for(unsigned j=i; j<n-n%4 && j<i+64; j++) sum+=__builtin_popcountll(data[j]);
            want ^= sum;
        }
        batch_k_pair_chunk result=batch_value_chunk((LaserSliceU64){data,n});
        assert(!result.status && result.value==want);
    }
}"#,
    );
    t.run(
        "clang",
        &["-O2", "-Ibatch", "count.c", "batch/lib.a", "-o", "count"],
        true,
    );
    t.run("./count", &[], true);
    let mut linked = args.to_vec();
    linked.extend(["--require-linked-entries", "count"]);
    assert!(build(&t, "image", &linked).contains(r#""symbol":"_batch_value_chunk""#));
}
