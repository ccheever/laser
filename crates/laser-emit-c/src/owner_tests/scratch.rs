//! @ref LLP 0034.005#temporary-arrays-in-paged-owners — scratch never
//! crosses the public boundary, even when forwarded through helpers.
use super::*;
use laser_ir::{IrStmt, PureExpr, ScalarTy, Ty};

const SOURCE: &str = r#"record Item:
	x: u32
fn read(src: FixedArray[u32, 6], i: u32) -> u32:
	return src.at(i)
fn transfer(src: FixedArray[u32, 6], edit dst: FixedArray[u32, 6], i: u32, j: u32) -> u32:
	let x=read(src:, i:)
	dst[j]=x+17
	return read(src: dst, i: j)
owner Table:
	rows: Arena[Item]=arena_new(0)
	fn run(i: u32, j: u32) -> u32:
		var a: FixedArray[u32, 6]=fixed_new()
		var b: FixedArray[u32, 6]=fixed_new()
		a[5]=25
		return transfer(src: a, edit dst: b, i:, j:)
"#;

#[test]
fn temporary_bounds_hold_even_with_unchecked_annotations() {
    let (beam, owner) = host_owner(SOURCE, "Table").unwrap();
    let mut m = elaborate_source("temp", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    verify_module(&mut m);
    let mut marks = 0;
    for f in &mut m.functions {
        for stmt in &mut f.body {
            match stmt {
                IrStmt::SliceLoad { unchecked, .. } | IrStmt::SliceStore { unchecked, .. } => {
                    *unchecked = true;
                    marks += 1;
                }
                _ => (),
            }
        }
    }
    assert_eq!(marks, 3);
    let driver = r#"
use host::{Session, Error};
unsafe extern "C" {
    fn refuse(n: i32);
    fn allocation_attempts() -> i32;
    fn allocated() -> i32;
}
fn main() {
    let mut s=Session::new(1).unwrap();
    for (i,j) in [(6,0),(0,6),(u32::MAX,0),(0,u32::MAX)] {
        s.create(0).unwrap();
        unsafe { refuse(1) };
        assert_eq!(s.run(0,5,0),Ok(42));
        assert_eq!(s.run(0,0,5),Ok(17));
        assert_eq!(s.run(0,i,j),Err(Error::Trap));
        assert_eq!(s.run(0,5,0),Err(Error::Trap));
        assert_eq!(unsafe { allocation_attempts() },0);
        unsafe { refuse(0) };
        s.restart();
    }
    drop(s);
    assert_eq!(unsafe { allocated() },0);
}
"#;
    let opts = EmitOptions {
        force_all_checks: true,
        ..Default::default()
    };
    let checked = emit_owner(&m, &owner, opts).unwrap();
    let pages = emit_paged_owner(&m, &owner, EmitOptions::default()).unwrap();
    assert_eq!(pages.checks_elided, 0);
    assert!(pages.checks_emitted >= marks);
    run_binding(checked, "temp", driver);
    run_binding(pages, "temp-paged", driver);
}

#[test]
fn temporary_operands_are_checked_after_rewrites() {
    let (beam, owner) = host_owner(SOURCE, "Table").unwrap();
    let mut m = elaborate_source("temp", &beam);
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    verify_module(&mut m);
    let emit = |m: &laser_ir::IrModule| emit_paged_owner(m, &owner, EmitOptions::default());
    emit(&m).unwrap();
    for case in 0..11 {
        let mut bad = m.clone();
        let mut changes = 0;
        for f in &mut bad.functions {
            if f.name == "transfer" {
                let src = f.params[0];
                for stmt in &mut f.body {
                    match (case, stmt) {
                        (0, IrStmt::SliceStore { slice, .. }) => *slice = src,
                        (1, IrStmt::SliceStore { index, .. }) => {
                            *index = PureExpr::Bool(true, index.span())
                        }
                        (2, IrStmt::SliceStore { value, .. }) => {
                            *value = PureExpr::Bool(true, value.span())
                        }
                        _ => continue,
                    }
                    changes += 1;
                }
            } else if f.name.ends_with("call_run") {
                if case == 9 {
                    let before = f.body.len();
                    f.body.retain(|stmt| {
                        !matches!(stmt, IrStmt::Let { dst, .. }
                        if f.locals[dst.0 as usize].name == "b")
                    });
                    changes += before - f.body.len();
                    continue;
                }
                for stmt in &mut f.body {
                    match (case, stmt) {
                        (3, IrStmt::Call { args, .. }) => args[0].1 = args[1].1.clone(),
                        (4, IrStmt::Call { args, .. }) => args[1].0 = laser_syntax::ParamMode::In,
                        (5, IrStmt::Call { args, .. }) => {
                            let PureExpr::Local(_, ty, _) = &mut args[0].1 else {
                                panic!()
                            };
                            *ty = Ty::FixedArray {
                                elem: ScalarTy::U32,
                                len: 5,
                            };
                        }
                        (
                            6,
                            IrStmt::Let {
                                dst,
                                value: PureExpr::FixedZero { len, .. },
                                ..
                            },
                        ) if f.locals[dst.0 as usize].name == "a" => *len = 5,
                        (7, IrStmt::Call { args, .. }) => {
                            let PureExpr::Local(dst, ..) = args[1].1 else {
                                panic!()
                            };
                            f.locals[dst.0 as usize].is_mut = false;
                        }
                        (
                            8,
                            IrStmt::Return {
                                value: Some(value), ..
                            },
                        ) => {
                            let a = f.locals.iter().find(|l| l.name == "a").unwrap();
                            *value = PureExpr::Local(a.id, a.ty, value.span());
                        }
                        (10, IrStmt::SliceStore { value, .. }) => {
                            let a = f.locals.iter().find(|l| l.name == "a").unwrap();
                            *value = PureExpr::Cast {
                                expr: Box::new(PureExpr::Local(a.id, a.ty, value.span())),
                                to: ScalarTy::U32,
                                sign_ext_bits: 0,
                                span: value.span(),
                            };
                        }
                        _ => continue,
                    }
                    changes += 1;
                }
            }
        }
        assert_eq!(changes, 1, "mutation {case}");
        assert!(emit(&bad).is_err(), "mutation {case}");
    }
}

#[test]
fn temporary_arrays_stay_private() {
    for (message, source) in [
        (
            "owner methods take named values",
            SOURCE.replace("fn run(i:", "fn run(extra: FixedArray[u32, 6], i:"),
        ),
        (
            "invalid or duplicate owner field",
            SOURCE.replace(
                "owner Table:",
                "owner Table:\n\textra: FixedArray[u32, 6]=fixed_new()",
            ),
        ),
        (
            "expected one typed field per line",
            SOURCE.replace("x: u32", "x: FixedArray[u32, 6]"),
        ),
    ] {
        let error = host_owner(&source, "Table").err().unwrap();
        assert!(error.contains(message), "{error}");
    }
    for (name, source) in [
        (
            "derived view",
            SOURCE.replace("a[5]=25", "let extra=a.as_slice()"),
        ),
        ("whole copy", SOURCE.replace("a[5]=25", "b=a")),
    ] {
        let (beam, owner) = host_owner(&source, "Table").unwrap();
        let mut m = elaborate_source("temp", &beam);
        assert!(!m.has_errors(), "{name}: {:?}", m.diagnostics);
        verify_module(&mut m);
        assert!(
            emit_paged_owner(&m, &owner, EmitOptions::default()).is_err(),
            "{name}"
        );
    }
}

#[test]
fn temporary_budget_counts_multiple_locals_and_formals() {
    for n in [2, 512, 513] {
        let source = SOURCE
            .replace("u32, 6", &format!("u32, {n}"))
            .replace("a[5]", "a[1]");
        let (beam, owner) = host_owner(&source, "Table").unwrap();
        let mut m = elaborate_source("temp", &beam);
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        verify_module(&mut m);
        let result = emit_paged_owner(&m, &owner, EmitOptions::default());
        if n > 512 {
            assert!(result.err().unwrap().contains("4096 bytes"));
        } else {
            result.unwrap();
        }
    }
}
