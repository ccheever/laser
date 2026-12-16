//! @ref LLP 0043.039.002#revision — incomplete inspection or a stale
//! build must not look like evidence of a working program.
use super::{LASER, Trial};
use std::{fs, process::Command};

const JOIN: &str = "--join-beam=extra.lsr";
const CALLER: &str = "pub fn valid(label:Slice[u8])->bool:\n  return validate_utf8_range(bytes:label,start:0,end:label.len)\n";
const INC: &str = "pub fn inc(inout x:u32)->bool {\n  x=x+1\n  return true\n}\n";
const INPUT: &str = "pub fn answer()->u32:\n  var x=2\n  let _=inc(edit x:x)\n  return x\n";

fn refused(t: &Trial, flags: &[&str], msg: &str) {
    let result = Command::new(LASER)
        .current_dir(&t.0)
        .args(["lower-k", "app.lsrk"])
        .args(flags)
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&result.stderr);
    assert!(
        !result.status.success() && result.stdout.is_empty() && error.contains(msg),
        "{flags:?} {result:?}"
    );
}

#[test]
fn supplied_before_lowering() {
    let t = Trial::new("joined-text");
    let src = format!(
        "{CALLER}\npub fn part(label:Slice[u8],start,end:u32)->bool:\n  return validate_utf8_range(bytes:label,start:start,end:end)\n"
    );
    t.write("app.lsrk", &src);
    t.write("extra.lsr", include_str!("../../../../std/utf8.lsr"));
    refused(&t, &[], "LSR0102");
    let lowered = t.run(LASER, &["lower-k", "app.lsrk", JOIN], true);
    assert!(lowered.contains("pub fn valid(") && lowered.contains("fn validate_utf8_range("));
    assert!(!lowered.contains("pub fn validate_utf8_range") && !lowered.contains("\n@export_abi"));
    assert!(lowered.contains("no_trap") && lowered.contains("bounds_eliminated"));
    let native = t.run(
        LASER,
        &[
            "build",
            "app.lsrk",
            JOIN,
            "--lean",
            "--emit-abi",
            "abi",
            "--static-lib",
            "lib.a",
        ],
        true,
    );
    assert!(
        native.contains("certify no_alloc") && native.contains("no_trap"),
        "{native}"
    );
    let h = fs::read_to_string(t.0.join("abi/app.h")).unwrap();
    assert!(h.contains("laser_valid(") && !h.contains("laser_validate_utf8_range("));
    t.run(
        LASER,
        &[
            "build",
            "app.lsrk",
            JOIN,
            "--lean",
            "--target=wasm32",
            "-o",
            "app.wasm",
        ],
        true,
    );
    let wasm = fs::read(t.0.join("app.wasm")).unwrap();
    assert!(wasm.starts_with(b"\0asm"));
    replay(&t);
    t.write(
        "app.lsrk",
        &CALLER.replace("  return", "  let _=missing(label)\n  return"),
    );
    refused(&t, &[JOIN], "app.lsrk:2: [LSR0102]");
    t.run(
        LASER,
        &[
            "build",
            "app.lsrk",
            JOIN,
            "--lean",
            "--target=wasm32",
            "-o",
            "app.wasm",
        ],
        false,
    );
    assert_eq!(wasm, fs::read(t.0.join("app.wasm")).unwrap());
}

#[test]
fn check_arguments_before_inference() {
    let t = Trial::new("joined-edits");
    t.write("extra.lsr", INC);
    t.write("app.lsrk", INPUT);
    assert!(
        t.run(LASER, &["lower-k", "app.lsrk", JOIN], true)
            .contains("inout x:")
    );
    for (call, error) in [
        ("inc(x:x)", "edit x:"),
        ("inc(x)", "edit x:"),
        ("inc(edit y:x)", "LSR0109"),
        ("inc(edit x:1)", "LSR1003"),
        ("inc(x:inc(x))", "edit x:"),
        ("x.inc()", "unknown method"),
    ] {
        t.write("app.lsrk", &INPUT.replace("inc(edit x:x)", call));
        refused(&t, &[JOIN], error);
    }
    t.write("extra.lsr", "fn inc(in x:u32)->bool { return true }\n");
    t.write("app.lsrk", INPUT);
    refused(&t, &[JOIN], "LSR0107");
    t.write(
        "extra.lsr",
        "fn inc(inout x:u32,inout y:u32)->bool { return true }\n",
    );
    t.write("app.lsrk", &INPUT.replace("edit x:x", "edit y:x,edit x:x"));
    refused(&t, &[JOIN], "LSR0109");
    let field = "record Pair:\n  left:u32\n  right:u32\npub fn run(n:u32)->u32:\n  var p=Pair(left:n,right:1)\n  let _=inc(edit x:p.left)\n  return p.left\n";
    t.write(
        "app.lsrk",
        &field.replace("edit x:p.left", "edit x:p.left,edit y:p.left"),
    );
    refused(&t, &[JOIN], "app.lsrk:6: [LSR1003] aliasing conflict");
    t.write(
        "app.lsrk",
        &field.replace("edit x:p.left", "edit x:p.left,edit y:p.right"),
    );
    refused(&t, &[JOIN], "app.lsrk:6: [LSR1003] aliasing conflict");
    // The existing rule reserves the whole record, even for siblings.
    // Exercise two independent roots and an ignored false result instead.
    let pair = field
        .replace(
            "  let _=inc(edit x:p.left)",
            "  var q=Pair(left:0,right:1)\n  let _=inc(edit x:p.left,edit y:q.right)",
        )
        .replace("return p.left", "return p.left*10+q.right");
    t.write("app.lsrk", &pair);
    t.write(
        "extra.lsr",
        "fn inc(inout x:u32,inout y:u32)->bool {\n  x=x+2\n  y=y+3\n  return false\n}\n",
    );
    t.run(
        LASER,
        &[
            "build",
            "app.lsrk",
            JOIN,
            "--lean",
            "--release",
            "--static-lib",
            "both.a",
            "--emit-abi",
            "both",
        ],
        true,
    );
    t.write("both.c","#include \"both/app.h\"\nint main(void){uint32_t result=0;return laser_run(7,&result) || result!=94;}\n");
    t.run("clang", &["both.c", "both.a", "-o", "client"], true);
    t.run("./client", &[], true);
    t.write("app.lsrk", field);
    t.write("extra.lsr", INC);
    refused(&t, &[JOIN], "differs from checked K");
    t.run(
        LASER,
        &[
            "build",
            "app.lsrk",
            JOIN,
            "--lean",
            "--release",
            "--static-lib",
            "lib.a",
            "--emit-abi",
            "abi",
        ],
        true,
    );
    t.write("client.c","#include \"abi/app.h\"\nint main(void){uint32_t result=0;return laser_run(7,&result) || result!=8;}\n");
    t.run("clang", &["client.c", "lib.a", "-o", "client"], true);
    t.run("./client", &[], true);
}

#[test]
fn reject_ambiguous_or_incomplete_units() {
    let t = Trial::new("joined-input");
    t.write("app.lsrk", INPUT);
    refused(&t, &[JOIN], "extra.lsr");
    for (body, msg) in [
        ("", "empty"),
        ("// ok\nfn inc(", "extra.lsr:2"),
        (
            "// ok\nfn inc(inout x:u32)->u32 { return answer() }",
            "extra.lsr:2",
        ),
        ("// ok\nfn answer()->u32 {return 2}", "extra.lsr:2"),
        ("fn as_u32()->u32 {return 2}", "reserved"),
        ("@test\nfn inc()->u32 {return 2}", "only bare"),
        ("@export_abi(x)\nfn inc()->u32 {return 2}", "only bare"),
        ("record D { x:u32 }", "expected Beam functions"),
        (
            "use std.fmt_bytes.{to_lower_ascii}\n",
            "expected Beam functions",
        ),
    ] {
        t.write("extra.lsr", body);
        refused(&t, &[JOIN], msg);
    }
    t.write(
        "extra.lsr",
        &format!(
            "// pub @export_abi\nconst text:Slice[u8]=b\"pub @export_abi\"\n@export_abi\n{INC}"
        ),
    );
    let log = t.run(LASER, &["lower-k", "app.lsrk", JOIN], true);
    assert!(log.contains("b\"pub @export_abi\""), "{log}");
    for prefix in [
        "from \"std:fmt_bytes\" import to_lower_ascii\n",
        "extern fn other()->u32\n",
    ] {
        t.write("app.lsrk", &format!("{prefix}{INPUT}"));
        refused(&t, &[JOIN], "app.lsrk");
    }
    t.write("app.lsrk", INPUT);
    for flags in [
        &[JOIN, JOIN][..],
        &["--join-beam"],
        &["--join-beam="],
        &["--join-beam=app.lsrk"],
        &[JOIN, "--host"],
        &[JOIN, "--lean"],
        &[JOIN, "a.lsrk"],
    ] {
        refused(&t, flags, "--join-beam");
    }
    for cmd in ["check", "test", "verify", "run", "query", "fmt"] {
        let msg = t.run(LASER, &[cmd, "app.lsrk", JOIN], false);
        assert!(msg.contains("--join-beam"), "{cmd} {msg}");
    }
    for flag in [
        "--host",
        "--exe",
        "--asm",
        "--owner",
        "--k-modules",
        "--wasm-export",
        "--wasm-ld-arg=--export-all",
        "--wasm-shim",
        "--std-dir",
        "--entry",
        "--batch-lean",
    ] {
        let msg = t.run(LASER, &["build", "app.lsrk", JOIN, flag], false);
        assert!(msg.contains("--join-beam"), "{flag} {msg}");
    }
}

#[test]
fn width_and_warm_proof_belong_to_the_input() {
    let t = Trial::new("joined-proofs");
    let src = "pub fn run(n:u32)->u32:\n  return take(n)\n";
    t.write("app.lsrk", src);
    let safe = "// a private helper\nfn leaf(in n:u32)->u32\n certify: no_trap\n{ return n }\npub fn take(in n:u32)->u32 { return leaf(n) }\n";
    let sized = format!("{safe}\nfn sized(in x:usize)->usize {{ return x }}\n");
    t.write("extra.lsr", &sized);
    refused(&t, &[JOIN], "usize");
    let native = format!("--target=native{}", usize::BITS);
    for (target, output, kind) in [
        (native.as_str(), "lib.a", "--static-lib"),
        ("--target=wasm32", "app.wasm", "-o"),
    ] {
        t.write("extra.lsr", &sized);
        t.run(LASER, &["lower-k", "app.lsrk", JOIN, target], true);
        let args = ["build", "app.lsrk", JOIN, target, "--lean", kind, output];
        for _ in 0..2 {
            t.run(LASER, &args, true);
        }
        let old = fs::read(t.0.join(output)).unwrap();
        t.write("extra.lsr", &sized.replace("return n }", "return n+1 }"));
        let log = t.run(LASER, &args, false);
        assert!(
            log.contains("extra.lsr:2")
                && log.contains("failed certify no_trap")
                && !log.contains("declared on K line"),
            "{log}"
        );
        assert_eq!(old, fs::read(t.0.join(output)).unwrap());
    }
}

// @ref LLP 0043.039.003#controls — independent boolean oracle.
// A safe validator which always returns true must fail these checks.
fn replay(t: &Trial) {
    use laser_pilot::{ExecOutcome, PilotState, Val};
    let source = fs::read_to_string(t.0.join("app.lsrk")).unwrap();
    let (k, _, _) = laser_syntax::compact::lower_join_input(&source).unwrap();
    let private = fs::read_to_string(t.0.join("extra.lsr")).unwrap().replacen(
        "@export_abi\npub fn validate_utf8_range",
        "fn validate_utf8_range",
        1,
    );
    let m = laser_ir::elaborate_joined_k("app", &k, &private, None);
    assert!(!m.has_errors() && m.functions.iter().filter(|f| f.export_abi).count() == 2);
    let mut client = String::from(
        r#"include!("abi/app.rs");
fn main(){
    let mutant=std::env::args().len()>1;
    let cases:&[(&[u8],u32,u32,bool,bool)]=&[
"#,
    );
    let mut js = String::from(
        r#"const assert=require('node:assert/strict');
const m=new WebAssembly.Module(require('node:fs').readFileSync('app.wasm'));
const w=new WebAssembly.Instance(m).exports;
assert.deepEqual(Object.keys(w).filter(k=>k.startsWith('laser_')).sort(),['laser_part','laser_valid']);
const base=w.__heap_base.value;
w.memory.grow(1);
const buf=new Uint8Array(w.memory.buffer);
function check(x,s,e,full,part){
  new Uint32Array(buf.buffer,base,2).set([base+32,x.length]);
  buf.set(x,base+32);
  for(const [fn,args,ok] of [[w.laser_valid,[],full],[w.laser_part,[s,e],part]]){
    buf[base+16]=9;
    assert.equal(fn(base,...args,base+16),0);
    assert.equal(buf[base+16],Number(ok));
  }
}
"#,
    );
    for n in [0, 8, 16, 64, 65] {
        for tail in [
            "é".as_bytes(),
            b"\xf0\x9f\xa6\x80",
            b"\xed\xa0\x80",
            b"\xc0\x80",
            b"\xf4\x90\x80\x80",
        ] {
            let mut x = vec![b'a'; n];
            x.extend(tail);
            let len = x.len();
            let ok = |b: &[u8]| std::str::from_utf8(b).is_ok();
            let full = ok(&x);
            for (s, e) in [
                (n, len),
                (0, len - 1),
                (0, n),
                (len, len),
                (len, 0),
                (0, len + 1),
            ] {
                let part = x.get(s..e).is_some_and(ok);
                js.push_str(&format!("check({x:?},{s},{e},{full},{part});\n"));
                client.push_str(&format!("(&{x:?},{s},{e},{full},{part}),\n"));
                let mut pilot = PilotState::new(&m, 100_000);
                let bytes = Val::Bytes(x.clone());
                assert_eq!(
                    pilot.eval_fn("valid", &mut [bytes.clone()]),
                    ExecOutcome::Return(Val::Bool(full))
                );
                assert_eq!(
                    pilot.eval_fn(
                        "part",
                        &mut [bytes, Val::Int(s as i128), Val::Int(e as i128)]
                    ),
                    ExecOutcome::Return(Val::Bool(part))
                );
            }
        }
    }
    client.push_str(
        r#"];
    assert!(cases.iter().any(|row| !row.4));
    for &(x,start,end,all,range) in cases {
        assert_eq!(valid(x),Ok(mutant || all));
        assert_eq!(part(x,start,end),Ok(mutant || range));
    }
}
"#,
    );
    t.write("client.rs", &client);
    t.write("oracle.cjs", &js);
    t.run("node", &["oracle.cjs"], true);
    t.write("mutant.lsr", "pub fn validate_utf8_range(in bytes: Slice[u8],in start:u32,in end:u32)->bool\n  certify: no_trap\n{ return true }\n");
    let log = t.run(
        LASER,
        &[
            "build",
            "app.lsrk",
            "--join-beam=mutant.lsr",
            "--lean",
            "--static-lib",
            "wrong.a",
        ],
        true,
    );
    assert!(log.contains("certify no_trap"), "{log}");
    for (lib, flags) in [("lib.a", &[][..]), ("wrong.a", &["mutant"][..])] {
        t.run(
            "rustc",
            &[
                "--edition=2024",
                "client.rs",
                "-C",
                &format!("link-arg={lib}"),
                "-o",
                "client",
            ],
            true,
        );
        t.run("./client", flags, true);
    }
}
