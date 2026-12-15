
#[test]
fn cd_path_projection() {
    use exact_plan::{builder::PlanBuilder, RegionKind, TypeKind, asm::Asm};
    assert!(within_steps(2, 65532));
    assert!(!within_steps(2, 65533));
    let part = ResourcePart::HasMore;
    assert_eq!(super::cell(10, 2, 1, part), 18 + super::PAGE_CELLS + (part as usize - 4));
    #[cfg(target_pointer_width = "64")]
    {
        let n = 1usize << 32;
        assert!(!within_steps(n, 1));
        assert!(!within_steps(0, n));
        assert_eq!(length_index(Some(n)), n + 1);
        assert_eq!(resource_at(n, n + 4), Some(1));
        assert_eq!(resource_at(0, (n - 1) * 4), Some(n - 1));
        assert_eq!(super::cell(n, 2, 0, part), n + 8);
    }
    let mut b = PlanBuilder::new(0, 0);
    let n = b.primitive(TypeKind::Number);
    b.source("load", &[], n);
    let feed = b.resource("feed", "load", &[], n, None);
    let mut code = Asm::new();
    code.load_resource(feed);
    let subject = b.code(code);
    b.region(RegionKind::Each, None, None, 0, subject, subject, 1);
    let data: crate::Data<true, true, true, true> = Default::default();
    let page = Value::Number(3.);
    let costs = Cache::new(b.plan(), 0).project(&page, 0, ValueSize::container()).unwrap();
    let change = super::Change {
        state: Default::default(), delta: super::Delta::Put { index: 0, page, costs },
        has_more: false, capped: false, answered: true, projections: Default::default(),
        aggregate: Default::default(), request: None,
    };
    let questions = BTreeMap::from([(0usize, change.question())]);
    assert!(landing(&data, b.plan(), 0, &questions, None).is_some());
}
