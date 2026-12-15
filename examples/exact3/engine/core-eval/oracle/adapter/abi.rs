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
