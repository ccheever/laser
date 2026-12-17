//! @ref LLP 0048.003#revision — hardware probes run only the
//! private guarded adapter, including deliberately shortened views.
use super::*;
use std::fmt::Write;

const HEAD: &str = "machine arm64 pair:
  bind x0=base(xs)
  bind x1=i
  returns x7
  start:
";
const VECTOR: &str = "    ldp q0, q1, [x0]
    uaddlp v2.8h, v0.16b
    uadalp v2.8h, v1.16b
    rshrn v0.8b, v2.8h, #2
    rshrn2 v0.16b, v2.8h, #2
    str q0, [x0]
    umov x7, v0.d[0]
    ret
";

#[test]
fn reject_changed_vector_link_before_execution() {
    let listing = format!("{HEAD}{VECTOR}");
    for change in [
        ("ldp q0, q1, [x0]", "ldp q1, q0, [x0]"),
        ("uaddlp v2.8h", "saddlp v2.8h"),
        ("uadalp v2.8h, v1.16b", "uadalp v2.4s, v1.8h"),
        ("rshrn v0.8b", "shrn v0.8b"),
        ("rshrn2 v0.16b", "rshrn v0.8b"),
        ("str q0, [x0]", "str d0, [x0]"),
        ("str q0, [x0]", "str q0, [x0], #16"),
        ("str q0, [x0]", "nop\nstr q0, [x0]"),
    ] {
        let err = build_run(&listing, Some(change), "return 1;").unwrap_err();
        let expected = if change.1.starts_with("nop") {
            "linked extent"
        } else {
            "linked listing"
        };
        assert!(err.contains(expected), "{change:?} {err}");
    }
}

#[test]
fn wide_transfer_checks_complete_extent_before_mutation() {
    let graph = format!(
        "{HEAD}    ld2 {{v2.8b, v3.8b}}, [x0]
    movi v4.16b, #177
    st2 {{v3.16b, v4.16b}}, [x0], #32
    umov x7, v3.d[1]
    ret
"
    );
    build_run(
        &graph,
        None,
        r#"
        unsigned char data[32];
        uint64_t trace[5];
        for(unsigned n=0;n<=32;n++){
            for(int i=0;i<32;i++)data[i]=i+1;
            frame.bounds[0][0]=frame.reg[0][0]=(uintptr_t)data;
            frame.bounds[0][1]=(uintptr_t)data+n;
            if(laser_trial(&frame,5,trace)!=(n<32?2:0))fail("structure extent");
            if(n<32 && frame.reg[0][0]!=(uintptr_t)data)fail("partial writeback");
            if(n==32 && frame.reg[7][0]!=0)fail("upper lane");
            for(int i=0;i<32;i++)
                if(data[i]!=(n<32 ? i+1 : (i%2 ? 177 : (i<16 ? i+2 : 0))))fail("partial structure mutation");
        }
    "#,
    )
    .unwrap();
}

#[test]
fn all_narrow_shifts_round_modulo_the_result_width() {
    let mut graph = format!("{HEAD}    ldr q0, [x0]\n");
    let mut probes = String::from(
        r#"
        uint8_t data[1024];
        uint64_t trace[256];
        frame.bounds[0][0]=frame.reg[0][0]=(uintptr_t)data;
        frame.bounds[0][1]=(uintptr_t)data+sizeof data;
        for(int j=0;j<259;j++){
            for(int i=0;i<16;i++)data[i]=j<256?j:(i*73+j);
            if(laser_trial(&frame,256,trace))fail("narrow trial");
    "#,
    );
    let mut off = 16;
    for (bits, d, a) in [(8, "8b", "8h"), (16, "4h", "4s"), (32, "2s", "2d")] {
        for shift in 1..=bits {
            for (op, bias) in [("shrn", 0), ("rshrn", 1u64 << (shift - 1))] {
                writeln!(
                    graph,
                    "    {op} v2.{d}, v0.{a}, #{shift}\n    str d2, [x0, #{off}]"
                )
                .unwrap();
                writeln!(
                    probes,
                    r#"for(int k=0;k<64/{bits};k++){{
                    unsigned __int128 x=0;
                    uint64_t y=0;
                    memcpy(&x,data+k*({bits}/4),{bits}/4);
                    memcpy(&y,data+{off}+k*({bits}/8),{bits}/8);
                    if(y!=(((x+{bias}ULL)>>{shift})&((1ULL<<{bits})-1)))fail("lane result");
                }}"#
                )
                .unwrap();
                off += 8;
            }
        }
    }
    graph.push_str("    ldr d0, [x0, #8]\n    umov x7, v0.d[1]\n    ret\n");
    probes.push_str("if(frame.reg[7][0])fail(\"D load upper bits\");}");
    build_run(&graph, None, &probes).unwrap();
}
