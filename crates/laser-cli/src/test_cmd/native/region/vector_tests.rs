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

// @ref LLP 0048.005#revision — every permitted shape, including
// coincident maps. Inputs use distinct numbered bytes, both signs.
#[test]
fn complete_shape_corpus_on_hardware() {
    let mut graph = format!("{HEAD}    ldp q0, q1, [x0]\n");
    let mut probes = String::from(
        r#"
        unsigned char data[2048];
        uint64_t trace[400];
        for(int i=0;i<32;i++)data[i]=(i*71+93)&255;
        frame.bounds[0][0]=frame.reg[0][0]=(uintptr_t)data;
        frame.bounds[0][1]=(uintptr_t)data+sizeof data;
        if(laser_trial(&frame,400,trace))fail("shape trial");
    "#,
    );
    let mut off = 32;
    let fixture = include_str!("../../../../../laser-pilot/src/region/tests/routes.txt");
    for line in fixture.lines() {
        let (_, rest) = line.split_once(' ').unwrap();
        let (bytes, text) = rest.split_once(' ').unwrap();
        writeln!(
            graph,
            "    movi v2.16b, #255\n    {text}\n    str q2, [x0, #{off}]"
        )
        .unwrap();
        let want = bytes
            .as_bytes()
            .chunks_exact(2)
            .map(|s| format!("0x{}", std::str::from_utf8(s).unwrap()))
            .collect::<Vec<_>>()
            .join(",");
        writeln!(
            probes,
            "if(memcmp(data+{off},(unsigned char[]){{{want}}},16))fail(\"lane {off}\");"
        )
        .unwrap();
        off += 16;
    }
    assert_eq!(off, 32 + 114 * 16);
    graph.push_str("    umov x7, v2.d[0]\n    ret\n");
    build_run(&graph, None, &probes).unwrap();
}

#[test]
fn coincident_lane_maps_still_require_the_declared_encoding() {
    let graph = format!(
        "{HEAD}    ldp q0, q1, [x0]\n    perm v2.2d, v0.2d, v1.2d, [0 2], #zip1\n    umov x7, v2.d[0]\n    ret\n"
    );
    for other in ["trn1", "uzp1"] {
        let err = build_run(&graph, Some(("zip1", other)), "return 1;").unwrap_err();
        assert!(err.contains("linked listing"), "{err}");
    }
}

// The numbered-byte inputs above have equal parity across sources.
// Exercise rounding, negative odd differences and both kinds of alias
// against independently widened arithmetic on the hardware too.
#[test]
fn destructive_halving_on_odd_extrema() {
    let mut graph = HEAD.to_owned();
    let mut c = String::from(
        r#"
        unsigned char data[2048];
        uint64_t trace[400];
        frame.bounds[0][0]=frame.reg[0][0]=(uintptr_t)data;
        frame.bounds[0][1]=(uintptr_t)data+sizeof data;
        const uint32_t values[]={0,1,2,0x7fffffff,0x80000000,0xffffffff,0x7fff7f7f,0x80008080,0x80007fff};
        for(unsigned i=0;i<9;i++)for(unsigned j=0;j<9;j++){
            for(int k=0;k<16;k+=4){
                memcpy(data+k,values+i,4);
                memcpy(data+16+k,values+j,4);
            }
            if(laser_trial(&frame,400,trace))fail("destructive halving");
    "#,
    );
    let mut off = 32;
    for (n, d, q) in [
        (8, "8b", false),
        (16, "4h", false),
        (32, "2s", false),
        (8, "16b", true),
        (16, "8h", true),
        (32, "4s", true),
    ] {
        for sign in ["s", "u"] {
            for op in ["hadd", "rhadd", "hsub"] {
                for (dest, src) in [(0, 1), (1, 1), (0, 0)] {
                    writeln!(graph,"    ldp q0, q1, [x0]\n    {sign}{op} v{dest}.{d}, v0.{d}, v{src}.{d}\n    str q{dest}, [x0, #{off}]").unwrap();
                    let signed = i32::from(sign == "s");
                    let sub = i32::from(op == "hsub");
                    let round = i32::from(op == "rhadd");
                    let width = if q { 128 } else { 64 };
                    writeln!(
                        c,
                        r#"for(unsigned k=0;k<128/{n};k++){{
                        int64_t a=0,b=0,got=0,mod=1LL<<{n};
                        memcpy(&a,data+k*({n}/8),{n}/8);
                        memcpy(&b,data+{src}*16+k*({n}/8),{n}/8);
                        memcpy(&got,data+{off}+k*({n}/8),{n}/8);
                        if({signed} && a>=mod/2)a-=mod;
                        if({signed} && b>=mod/2)b-=mod;
                        int64_t t=a+({sub}? -b:b)+{round};
                        int64_t floor=t/2-(t<0 && t%2!=0);
                        if(got!=(k*{n}>={width}?0:(floor&(mod-1))))fail("destructive {off}");
                    }}"#
                    )
                    .unwrap();
                    off += 16;
                }
            }
        }
    }
    graph.push_str("    umov x7, v0.d[0]\n    ret\n");
    c.push_str("}");
    build_run(&graph, None, &c).unwrap();
}

// @ref LLP 0048.006#revision — observe each direction directly
// against the byte oracle. Reading a store back through the matching
// tuple instruction would conceal a shared ordering error.
#[test]
fn every_tuple_shape_on_hardware() {
    let rows = include_str!("../../../../../laser-pilot/src/region/tests/tuples.txt")
        .lines()
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 212);
    for batch in rows.chunks(16) {
        let mut graph = format!("{HEAD}    add x2, x0, x1, lsl #0\n");
        let mut checks = String::from(
            r#"
            unsigned char data[16*192], expected[sizeof data];
            uint64_t trace[300];
            memset(data, 0xab, sizeof data);
            for(int i=0;i<16;i++)
                for(int j=0;j<64;j++)data[192*i+16+j]=j;
            memcpy(expected, data, sizeof data);
            frame.bounds[0][0]=frame.reg[0][0]=(uintptr_t)data;
            frame.bounds[0][1]=(uintptr_t)(data+sizeof data);
            frame.reg[1][0]=0;
            if(laser_trial(&frame,300,trace))fail("tuple run");
        "#,
        );
        for (index, &line) in batch.iter().enumerate() {
            let (_, tail) = line.split_once(' ').unwrap();
            let (answer, instr) = tail.split_once(' ').unwrap();
            let load = instr.starts_with("ld");
            let count = instr.matches('v').count();
            let base = index * 192 + 16;
            writeln!(graph, "    add x0, x2, #{base}").unwrap();
            for j in 0..count {
                let r = 32 - count + j;
                if load {
                    writeln!(graph, "    movi v{r}.16b, #255").unwrap()
                } else {
                    writeln!(graph, "    ldr q{r}, [x0, #{}]", j * 16).unwrap()
                }
            }
            if !load {
                writeln!(graph, "    add x0, x2, #{}", base + 80).unwrap();
            }
            writeln!(
                graph,
                "    {instr}\n    ldrb w6, [x0]\n    strb w6, [x2, #{}]",
                base + 160
            )
            .unwrap();
            if load {
                for j in 0..count {
                    writeln!(
                        graph,
                        "    str q{}, [x2, #{}]",
                        32 - count + j,
                        base + 80 + j * 16
                    )
                    .unwrap()
                }
            }
            let got = base + 80;
            let expected = answer
                .as_bytes()
                .chunks_exact(2)
                .map(|x| format!("0x{}", std::str::from_utf8(x).unwrap()))
                .collect::<Vec<_>>()
                .join(",");
            let advance = instr
                .rsplit_once('#')
                .map_or(0, |(_, x)| x.parse::<usize>().unwrap());
            let cursor = base + if load { 0 } else { 80 };
            writeln!(
                checks,
                r#"memcpy(expected+{got},(unsigned char[]){{{expected}}},{});
                expected[{}]=expected[{}];"#,
                answer.len() / 2,
                base + 160,
                cursor + advance
            )
            .unwrap();
        }
        checks
            .push_str("if(memcmp(data,expected,sizeof data))fail(\"tuple or surrounding bytes\");");
        graph.push_str("    mov x7, #1\n    ret\n");
        build_run(&graph, None, &checks).unwrap();
    }
}

#[test]
fn interleaving_and_arrangement_survive_linking() {
    let graph = format!(
        "{HEAD}    ld4 {{v0.4s, v1.4s, v2.4s, v3.4s}}, [x0]\n    st1 {{v0.16b, v1.16b, v2.16b, v3.16b}}, [x0], #64\n    mov x7, #0\n    ret\n"
    );
    for change in [
        ("ld4", "ld1"),
        (
            "st1 {v0.16b, v1.16b, v2.16b, v3.16b}",
            "st1 {v0.2d, v1.2d, v2.2d, v3.2d}",
        ),
        ("[x0], #64", "[x0]"),
    ] {
        let err = build_run(&graph, Some(change), "return 1;").unwrap_err();
        assert!(err.contains("linked listing"), "{err}");
    }
}

#[test]
fn tuple_store_is_one_checked_effect() {
    let graph = format!(
        "{HEAD}    movi v0.16b, #1\n    movi v1.16b, #2\n    movi v2.16b, #3\n    movi v3.16b, #4\n    st4 {{v0.16b, v1.16b, v2.16b, v3.16b}}, [x0], #64\n    mov x7, #1\n    ret\n"
    );
    build_run(
        &graph,
        None,
        r#"
        uint8_t bytes[66];
        uint64_t trace[8];
        for(int n=0;n<=64;n++){
            memset(bytes,123,sizeof bytes);
            frame.bounds[0][0]=frame.reg[0][0]=(uintptr_t)&bytes[1];
            frame.bounds[0][1]=frame.reg[0][0]+n;
            if(laser_trial(&frame,8,trace)!=(n<64?2:0))fail("tuple guard");
            for(int i=0;i<66;i++)
                if(bytes[i]!=(n==64 && i && i<65 ? (i-1)%4+1 : 123))fail("tuple effect");
        }
    "#,
    )
    .unwrap();
}

// @ref LLP 0049.014.000#revision — execute every modular shape on
// hardware with a tied operand, dirty upper bytes and a lane carry.
#[test]
fn modular_vector_shapes() {
    let mut graph = HEAD.to_owned();
    let mut probes = String::from(
        r#"
        unsigned char data[272];
        uint64_t trace[64];
        memset(data,255,sizeof data);
        memset(data+16,0,16);
        data[16]=1;
        data[7]=0;
        data[23]=255;
        frame.bounds[0][0]=frame.reg[0][0]=(uintptr_t)data;
        frame.bounds[0][1]=(uintptr_t)data+sizeof data;
        if(laser_trial(&frame,64,trace))fail("modular trial");
    "#,
    );
    let mut off = 32;
    for (shape, n, bits) in [
        ("8b", 8, 8),
        ("16b", 16, 8),
        ("4h", 4, 16),
        ("8h", 8, 16),
        ("2s", 2, 32),
        ("4s", 4, 32),
        ("2d", 2, 64),
    ] {
        for (op, sign) in [("add", "+"), ("sub", "-")] {
            writeln!(graph, "    ldp q0, q1, [x0]\n    {op} v0.{shape}, v0.{shape}, v1.{shape}\n    str q0, [x0, #{off}]").unwrap();
            writeln!(
                probes,
                r#"{{
                uint{bits}_t a[{}], b[{}], expected[{}]={{0}};
                memcpy(a,data,16);
                memcpy(b,data+16,16);
                for(int i=0;i<{n};i++)expected[i]=a[i]{sign}b[i];
                if(memcmp(data+{off},expected,16))fail("{op} {shape}");
            }}"#,
                128 / bits,
                128 / bits,
                128 / bits
            )
            .unwrap();
            off += 16;
        }
    }
    graph.push_str("    ldp q0, q1, [x0]\n    sub v0.2s, v1.2s, v0.2s\n    str q0, [x0, #256]\n    umov x7, v0.d[0]\n    ret\n");
    probes.push_str(
        r#"
        const uint32_t reversed[4]={2,0xfe000001,0,0};
        if(memcmp(data+256,reversed,16))fail("sub tied right");
    "#,
    );
    build_run(&graph, None, &probes).unwrap();
    let changed = ("add v0.4s, v0.4s, v1.4s", "sub v0.4s, v0.4s, v1.4s");
    let err = build_run(&graph, Some(changed), "return 1;").unwrap_err();
    assert!(err.contains("linked listing"), "{err}");
}

// @ref LLP 0049.015.000#revision — every possible index in every
// position, with wrap and a dirty destination tied to the first table.
#[test]
fn byte_table_hardware() {
    let mut graph = format!("{HEAD}    ldr q1, [x0]\n");
    let mut probes = String::from(
        r#"
        unsigned char data[352];
        uint64_t trace[128];
        for (int j=0;j<256;j++) {
            for (int i=0;i<16;i++) data[i]=(unsigned char)(i+j);
            for (int i=0;i<64;i++) data[16+i]=(unsigned char)(i+1);
            frame.bounds[0][0]=frame.reg[0][0]=(uintptr_t)data;
            frame.bounds[0][1]=(uintptr_t)data+sizeof data;
            if(laser_trial(&frame,128,trace))fail("byte table trial");
    "#,
    );
    let mut offset = 80;
    for count in 1..=4 {
        let group = (0..count)
            .map(|i| format!("v{}.16b", (29 + i) % 32))
            .collect::<Vec<_>>()
            .join(", ");
        for width in [8, 16] {
            for (op, miss) in [("tbl", "0"), ("tbx", "i+1")] {
                writeln!(graph,"    ldp q29, q30, [x0, #16]\n    ldp q31, q0, [x0, #48]\n    {op} v29.{width}b, {{{group}}}, v1.{width}b\n    str q29, [x0, #{offset}]").unwrap();
                writeln!(
                    probes,
                    r#"
                    for(int i=0;i<16;i++){{
                        int k=data[i];
                        int byte=i>={width}?0:k<16*{count}?k+1:{miss};
                        if(data[{offset}+i]!=byte)fail("{op} width {width} count {count}");
                    }}"#
                )
                .unwrap();
                offset += 16;
            }
        }
    }
    graph.push_str(
        "    movi v6.16b, #211\n    tbx v6.8b, {v30.16b, v31.16b}, v1.8b\n    str q6, [x0, #336]\n    tbx v1.16b, {v1.16b}, v1.16b\n    str q1, [x0, #16]\n    umov x7, v1.d[0]\n    ret\n",
    );
    probes.push_str(
        r#"
            for(int i=0;i<16;i++)
                if(data[336+i]!=(i>=8?0:data[i]<32?17+data[i]:211))fail("distinct TBX");
            for(int i=0;i<16;i++)
                if(data[16+i]!=(data[i]<16?data[data[i]]:data[i]))fail("three-way tie");
        }
    "#,
    );
    build_run(&graph, None, &probes).unwrap();
    let changed = ("tbx v1.16b, {v1.16b}", "tbl v1.16b, {v1.16b}");
    let err = build_run(&graph, Some(changed), "return 1;").unwrap_err();
    assert!(err.contains("linked listing"), "{err}");
}
