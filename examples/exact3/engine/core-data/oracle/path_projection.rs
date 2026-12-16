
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
    let staged=pages.stage(Default::default(),super::Delta::Keep,true);
    assert!(!staged.has_more && !staged.capped);
    assert_eq!(pages.count(&super::Delta::Keep),1);
    assert_eq!(pages.count(&super::Delta::Clear),0);
}

#[test]
fn cd_path_page_install() {
    let b=exact_plan::builder::PlanBuilder::default();
    for index in [0,1,2] {
        let cache=Cache::new(b.plan(),0);
        let page=Value::Number(11.);
        let costs=cache.project(&page,0,ValueSize::container()).unwrap();
        assert_eq!(costs.lengths[0],Value::Number(1.));
        let pages=super::Pages{ordinal:0,max:10,cursor_ty:exact_plan::TypesId(0),
            query:vec![],next:vec![],state:Default::default(),chunks:vec![Value::NONE;index.max(1)],
            aggregate:Default::default(),previous:Default::default(),projection:cache};
        let old=Value::list(pages.chunks.clone());
        assert!(pages.aggregate.set(old.clone()).is_ok());
        let mut r=crate::Resource {
            name:"feed".into(),source:"read".into(),ty:exact_plan::TypesId(0),context:0,
            placeholder:Value::NONE,baked:None,args:vec![],gate:None,mount:None,
            held:Default::default(),family:Some(Box::new(pages)),binding:0,fetch:None,
        };
        let change=super::Change{state:Default::default(),delta:super::Delta::Put{index,page,costs},
            has_more:false,capped:false,answered:true,projections:Default::default(),
            aggregate:Default::default(),request:None};
        super::install(&mut r,Box::new(change));
        let pages=r.pages().unwrap();
        assert_eq!(pages.chunks.len(),index+1);
        assert_eq!(*pages.previous.borrow(),(index!=0).then_some(old));
    }
}
