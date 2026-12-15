
#[test]
fn cd_path_book() {
    use exact_plan::{builder::PlanBuilder, TypeKind, TypesId};
    assert!(finite(&Value::Number(1.0)));
    assert!(!finite(&Value::Number(f64::INFINITY)));
    let mut data: Data<true, true, true, true> = Data::default();
    let seal = data.enable_accounts();
    assert_eq!(seal.len(), 32);
    assert!(seal.bytes().all(|b| b.is_ascii_hexdigit()));
    data.resources.push(Resource {
        name: "user".into(), source: "exactAccount".into(), ty: TypesId(0),
        context: 0, placeholder: Value::NONE, baked: None, args: vec![],
        gate: None, mount: None, held: Asked::default(),
        family: None, binding: 0, fetch: None,
    });
    data.note_account_answer(0, &Value::Number(7.));
    assert_eq!(data.account.as_ref().unwrap().cached, Some(Value::Number(7.)));

    let mut b = PlanBuilder::new(0, 0);
    let ty = b.primitive(TypeKind::String);
    let source = b.source("load", &[], ty);
    b.fetch(source, "GET", "/foo", "", &[], &[("x", "{secret:name}")], "", "", "");
    b.resource("feed", "load", &[], ty, None);
    assert!(kept::fetch_uses_secret(b.plan(), 0));
}
