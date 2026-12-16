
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

#[test]
fn cd_path_page_storage() {
    let mut cache=Cache::new(exact_plan::builder::PlanBuilder::default().plan(),0);
    for i in [9,1,3] {
        cache.views.insert(i,View {
            flat:PageProjection{resource:0,field:i,item:exact_plan::TypesId(0),pc:0},
            maximum:None,value:OnceCell::new(),previous:RefCell::new(None),
            #[cfg(debug_assertions)]
            reads:Default::default(),
        });
    }
    assert_eq!(cache.views.get(&1).map(|v|v.flat.field),Some(1));
    assert!(cache.views.get(&2).is_none());
    assert!(cache.views.get(&usize::MAX).is_none());
    cache.commit_reads([(9,Value::Number(4.))].into());
    cache.invalidate(false);
    assert_eq!(*cache.views[&9].previous.borrow(),Some(Value::Number(4.)));
    cache.invalidate(true);
    assert!(cache.views[&9].previous.borrow().is_none());
    let pages=super::Pages{ordinal:0,max:10,cursor_ty:exact_plan::TypesId(0),
        query:vec![],next:vec![],state:Default::default(),chunks:vec![Value::NONE],
        aggregate:Default::default(),previous:Default::default(),projection:cache};
    assert_eq!(pages.count(&super::Delta::Keep),1);
    assert_eq!(pages.count(&super::Delta::Clear),0);
}
