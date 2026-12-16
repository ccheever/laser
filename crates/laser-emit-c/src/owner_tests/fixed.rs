//! @ref LLP 0043.013#host-slots — exercise real Rust calls and malformed initializers.
use super::*;
use laser_ir::{IrStmt, PureExpr, ScalarTy, Ty};

const FIXED: &str = r#"record Item:
	x:u32

owner Ring:
	buf: FixedArray[u8,16]=fixed_new()
	count: u32=0
	weights: FixedArray[f64,2]=fixed_new()
	a: Pool[Item]=pool_new(4096)
	b: Pool[Item]=pool_new(1024)

	fn offer(x:u8) -> bool:
		if count>=buf.len: return false
		buf[count]=x
		count+=1
		return true

	fn bits() -> u64:
		return f64_to_bits(weights[1])

	fn weigh(x:f64) -> bool:
		weights[1]=x
		return true

	fn read(i:u32) -> u8:
		return buf[i]
"#;

#[test]
fn independent_slots_and_retry_after_refusal() {
    let bundle = bind(FIXED).unwrap();
    let body = bundle
        .c_source
        .split("if (slot->ready) return 2;")
        .nth(1)
        .unwrap()
        .split("slot->ready = true;")
        .next()
        .unwrap();
    assert!(!body.contains("LaserFixed_u8_16 l_"));
    assert_eq!(body.matches("slot->f0 = (LaserFixed_u8_16){0};").count(), 1);
    assert_eq!(body.matches("slot->f2 = (LaserFixed_f64_2){0};").count(), 1);
    assert!(body.rfind("goto refused").unwrap() < body.find("slot->f0 =").unwrap());
    run_binding(
        bundle,
        "fixed-owner",
        r#"
use host::{Session,Error::*};
unsafe extern "C" { fn allocated()->i32; fn refuse(n:i32); }
fn main(){
    let mut s=Session::new(2).unwrap();
    unsafe {refuse(2)}
    assert_eq!(s.create(0),Err(Refused));
    assert_eq!(unsafe{allocated()},0);
    assert_eq!(s.read(0,0),Err(Closed));
    unsafe {refuse(0)}
    for i in 0..2 {
        s.create(i).unwrap();
        assert_eq!(s.bits(i), Ok(0));
        assert_eq!(s.read(i,15),Ok(0));
    }
    for n in 1..=16 {assert_eq!(s.offer(0,n),Ok(true));}
    assert_eq!(s.offer(0,99),Ok(false));
    assert_eq!(s.read(0,0),Ok(1));
    assert_eq!(s.read(0,15),Ok(16));
    assert_eq!(s.read(1,15),Ok(0));
    assert_eq!(s.weigh(0,-0.0),Ok(true));
    assert_eq!(s.bits(0),Ok(1<<63));
    assert_eq!(s.bits(1),Ok(0));
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.read(0,15),Ok(0));
    assert_eq!(s.bits(0),Ok(0));
    assert_eq!(s.offer(0,71),Ok(true));
    assert_eq!(s.read(0,0),Ok(71));
    assert_eq!(s.read(1,16),Err(Trap));
    assert_eq!(s.read(0,0),Err(Trap));
    s.restart();
    assert_eq!(unsafe{allocated()},0);
    s.create(0).unwrap();
    assert_eq!(s.read(0,0),Ok(0));
    drop(s);
    assert_eq!(unsafe{allocated()},0);
}
"#,
    );
}

#[test]
fn reject_over_budget_and_invalid_declarations() {
    let full = FIXED.replace("u8,16", "u8,4080");
    bind(&full).unwrap();
    for (from, to) in [
        ("u8,4080", "u8,4081"),
        ("u8,4080", "u8,0"),
        ("u8,4080", "i64,536870913"),
        ("u8,4080", "u8,COUNT"),
        ("u8,4080", "usize,1"),
        ("u8,4080", "Item,2"),
        ("buf:", "session buf:"),
        ("fixed_new()", "fixed_new(1)"),
        ("fixed_new()", "other()"),
        (
            "owner Ring:",
            "fn fixed_new() -> u8:\n\treturn 0\nowner Ring:",
        ),
    ] {
        let source = full.replace(from, to);
        assert!(host_owner(&source, "Ring").is_err(), "{to}");
    }
}

#[test]
fn require_one_matching_zero_per_field() {
    let (beam, _) = host_owner(FIXED, "Ring").unwrap();
    let mut m = elaborate_source("array", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    verify_module(&mut m);
    let idx = m
        .functions
        .iter()
        .position(|f| f.name.ends_with("_construct"))
        .unwrap();
    let pos = m.functions[idx]
        .body
        .iter()
        .position(|s| {
            matches!(
                s,
                IrStmt::Let {
                    value: PureExpr::FixedZero { .. },
                    ..
                }
            )
        })
        .unwrap();
    for case in 0..8 {
        let mut bad = m.clone();
        let (_, mut info) = host_owner(FIXED, "Ring").unwrap();
        let init = &mut bad.functions[idx];
        let def = init.body[pos].clone();
        let IrStmt::Let {
            dst,
            value: PureExpr::FixedZero { elem, len, .. },
            ..
        } = &mut init.body[pos]
        else {
            unreachable!()
        };
        let i = dst.0 as usize;
        match case {
            0 => {
                init.body.remove(pos);
            }
            1 => init.body.insert(pos, def),
            2 => *elem = Ty::Scalar(ScalarTy::I32),
            3 => *len += 1,
            4 => {
                info.fields.remove(0);
            }
            5 => init.locals[i].id = init.locals[i + 1].id,
            6 => {
                *len = 4081;
                init.locals[i].ty = Ty::FixedArray {
                    elem: ScalarTy::U8,
                    len: *len,
                };
            }
            _ => info.fields.push(info.fields[0].clone()),
        }
        let why = emit_owner(&bad, &info, EmitOptions::default())
            .err()
            .unwrap();
        assert!(
            why.contains("array") || why.contains("fixed owner initializer"),
            "{case} {why}"
        );
        if case == 6 {
            assert!(why.contains("4096"))
        }
    }
}

// @ref LLP 0043.015.004#controls — exercise the generated signed boundary,
// including the caller's storage on the trap path.
#[test]
fn signed_words_are_borrowed_only_for_the_call() {
    let source = r#"owner Ring:
	n:i64=0
	fn load(words:Slice[i64], edit dst:Slice[i64]) -> u32:
		facets no_gc, fuel
		if words.len==0 or dst.len==0: return 0
		n=words[0]
		dst[0]=n
		return 1
	fn same(a:Slice[i64],b:Slice[i64]) -> bool:
		return a[0]==b[0]
	fn write(edit dst:Slice[i64]) -> i64:
		dst[0]=n
		return dst[1]
"#;
    let bundle = bind(source).unwrap();
    let (beam, owner) = host_owner(source, "Ring").unwrap();
    let mut m = elaborate_source("ring", &beam);
    verify_module(&mut m);
    assert!(emit_paged_owner(&m, &owner, EmitOptions::default()).is_err());
    let escaped = source.replace("-> u32:", "-> Slice[i64]:");
    assert!(matches!(host_owner(&escaped,"Ring"),Err(e) if e.contains("cannot escape")));

    let dir = std::env::temp_dir().join(format!("laser-words-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for (args, code) in [
        ("&words,&mut words", "E0502"),
        ("&[0u64],&mut words", "E0308"),
    ] {
        let main = format!(
            "fn check(s:&mut host::Session) {{ let mut words=[1i64]; let _=s.load(0,{args}); }}"
        );
        fs::write(dir.join("test.rs"), bundle.rust_ffi.clone() + &main).unwrap();
        let out = Command::new("rustc")
            .current_dir(&dir)
            .args([
                "--edition=2024",
                "--crate-type=lib",
                "--emit=metadata",
                "test.rs",
            ])
            .output()
            .unwrap();
        let errors = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success() && errors.contains(code), "{errors}");
    }
    fs::remove_dir_all(dir).unwrap();
    run_binding(
        bundle,
        "signed-slices",
        r#"
use host::{Session,Error::*};
unsafe extern "C" {fn allocation_attempts()->i32;}
fn main() {
    let mut s=Session::new(1).unwrap();
    let mut dst=[123, 456, 789];
    assert_eq!(s.load(0,&[9],&mut dst),Err(Closed));
    s.create(0).unwrap();
    let calls=unsafe{allocation_attempts()};
    assert_eq!(s.load(0,&[],&mut dst),Ok(0));
    assert_eq!(s.load(0,&[4],&mut []),Ok(0));
    for x in [i64::MIN,i64::MAX,-7] {
        let values=[3,x];
        assert_eq!(s.same(0,&values,&values),Ok(true));
        assert_eq!(s.load(0,&values[1..],&mut dst[1..]),Ok(1));
        assert_eq!(dst,[123,x,789]);
    }
    assert_eq!(unsafe{allocation_attempts()},calls);
    assert_eq!(s.write(0,&mut dst[2..]),Err(Trap));
    assert_eq!(dst,[123,-7,-7]);
    assert_eq!(s.load(0,&[9],&mut dst),Err(Trap));
    s.restart();
    s.create(0).unwrap();
    assert_eq!(dst,[123,-7,-7]);
    assert_eq!(s.write(0,&mut dst),Ok(-7));
    assert_eq!(dst,[0,-7,-7]);
}
"#,
    );
}
