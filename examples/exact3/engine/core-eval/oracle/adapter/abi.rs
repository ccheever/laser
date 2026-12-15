use exact_core_eval::{self as ce, Scope, Step, Trap};
use exact_plan::{builder::PlanBuilder, Plan, SlotsId, TypeKind, Value};

struct Host(Value);
impl Scope for Host {
    fn slot(&mut self, _: SlotsId, _: usize) -> Result<Value, Trap> {
        Ok(self.0.clone())
    }
    fn executable(&self, _: u32) -> Option<std::rc::Rc<[Step]>> {
        None
    }
    fn cut(&self, _: Option<u32>) -> Option<u16> {
        Some(0)
    }
}

#[test]
fn unchanged_handles() {
    let sibling = Value::list(vec![Value::Unit]);
    let v = Value::record(vec![
        sibling.clone(),
        Value::Number(f64::from_bits(0xfff8000000000300)),
    ]);
    let Value::Record(xs) = ce::one_nan(v) else {
        panic!()
    };
    assert!(ce::same(&sibling, &xs[0]));
    assert_eq!(xs[1].as_number().unwrap().to_bits(), ce::ONE_NAN);
}

#[test]
fn markers_and_projected_steps() {
    let mut host = Host(Value::list(vec![Value::Number(27.)]));
    let wire = [3, 37, 38, 0, 0, 40];
    let p = Plan::default();
    let result = ce::run_marked(
        &ce::lower(&wire).unwrap(),
        &wire,
        &p,
        &mut host,
        &[0, 2],
        |i, _, locals, bind| {
            assert_eq!(bind, i == 0);
            assert_eq!(locals.len(), i);
            Ok(bind.then_some(Value::Bool(true)))
        },
    )
    .unwrap();
    assert_eq!(result, Value::Bool(true));
    let mut steps = ce::lower(&[6, 0, 0, 0, 0, 33, 2, 40]).unwrap();
    steps[0].projected_length(SlotsId(0), 0);
    assert_eq!(ce::run(&steps, &p, &mut host).unwrap(), Value::Number(27.));
}

#[test]
fn capture_and_type_errors() {
    let mut builder = PlanBuilder::new(0, 1);
    let ty = builder.primitive(TypeKind::Number);
    let p = builder.finish().unwrap();
    let n = Value::Number(f64::INFINITY);
    assert!(ce::check_value(&p, ty, &n, true).is_ok());
    assert!(matches!(
        ce::check_value(&p, ty, &n, false),
        Err(ce::ValueError::NonFinite)
    ));
    assert!(matches!(
        ce::check_value(&p, ty, &Value::Unit, true),
        Err(ce::ValueError::Type)
    ));
}

struct Runtime {
    routes: ce::routes::Routes,
    refused: Vec<String>,
    resets: u32,
}
impl Scope for Runtime {
    fn slot(&mut self, _: SlotsId, pc: usize) -> Result<Value, Trap> {
        Err(Trap::Malformed { pc })
    }
    fn executable(&self, _: u32) -> Option<std::rc::Rc<[Step]>> {
        None
    }
    fn cut(&self, _: Option<u32>) -> Option<u16> {
        Some(0)
    }
    fn routes(&self) -> Option<&ce::routes::Routes> {
        Some(&self.routes)
    }
    fn refuse(&mut self, intent: &str, message: &str) {
        self.refused.push(format!("{intent} {message}"));
    }
    fn note_route_reset(&mut self) {
        self.resets += 1;
    }
    fn clock(&mut self) -> Option<f64> {
        Some(51.25)
    }
    fn geometry(
        &mut self,
        op: exact_plan::Stdlib,
        args: &[Value],
        pc: usize,
    ) -> Result<Value, Trap> {
        assert_eq!(args, &[Value::Unit]);
        assert_eq!(pc, 1);
        Ok(Value::Number(op as u32 as f64))
    }
}

#[test]
fn scope_calls_and_redirects() {
    let plan = contract::compile(
        r#"routes nav
  home "/"
    item "/item/:id: uint"
  redirect "/old/:id: uint" -> item status = 301
component Home
  state name = "abc"
  view
    text name
"#,
    )
    .unwrap();
    // The scope may have a different plan than the executing frame.
    let p = Plan::default();
    let (routes, router) = ce::routes::Routes::from_launch(&plan, "/").unwrap();
    let mut host = Runtime {
        routes,
        refused: vec![],
        resets: 0,
    };
    let run = |host: &mut Runtime, r: &Value, id: u8, url: &str| {
        let steps = ce::lower(&[38, 0, 0, 38, 1, 0, 33, id, 40]).unwrap();
        ce::run_with_locals(&steps, &p, host, &[r.clone(), Value::str(url)]).unwrap()
    };
    for id in [8, 9, 13, 14] {
        let redirected = run(&mut host, &router, id, "/old/42#here");
        let direct = run(&mut host, &router, id, "/item/42#here");
        assert_ne!(router, direct);
        assert_eq!(redirected, direct, "verb {id}");
    }
    assert_eq!(host.resets, 2);
    assert!(host.refused.is_empty());
    let invalid = run(&mut host, &router, 9, "/old/not-a-number");
    assert_eq!(invalid, router);
    assert_eq!(host.refused, ["push no route matches /old/not-a-number"]);
    let (routes, rooted) = ce::routes::Routes::from_launch_rooted(&plan, "/item/42").unwrap();
    host.routes = routes;
    let top = ce::lower(&[38, 0, 0, 33, 17, 40]).unwrap();
    assert_eq!(
        ce::run_with_locals(&top, &p, &mut host, &[rooted]).unwrap(),
        Value::Number(1.)
    );
    for id in [31, 32] {
        assert_eq!(
            ce::run(&ce::lower(&[4, 33, id, 40]).unwrap(), &p, &mut host).unwrap(),
            Value::Number(id as f64)
        );
    }
    assert_eq!(
        ce::run(&ce::lower(&[33, 0, 40]).unwrap(), &p, &mut host).unwrap(),
        Value::Number(51.25)
    );
    assert!(matches!(
        ce::run(
            &ce::lower(&[33, 0, 40]).unwrap(),
            &p,
            &mut Host(Value::Unit)
        ),
        Err(Trap::TypeMismatch { pc: 0, .. })
    ));
}
