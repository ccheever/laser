
#[test]
fn cd_path_mutations() {
    let mut row = Mutation::default();
    assert!(row.conclude(true, 5, None));
    assert!(!row.conclude(true, 4, None));
    let mut b = exact_plan::builder::PlanBuilder::new(0, 0);
    let source = b.str("read");
    b.mutation("save", SlotsId(0), exact_plan::TypesId(0));
    let mut data: Data<true, true, true, true> = Data::default();
    data.mutations.push(Mutation::default());
    let send = Send { pc: 0, index: 0, source, args: vec![] };
    assert!(data.mutations(b.plan(), vec![send], BTreeSet::new(), None, None).is_ok());
}

#[test]
fn cd_path_refresh_counts() {
    let mut b=exact_plan::builder::PlanBuilder::default();
    let ty=exact_plan::TypesId(0);
    let feed=b.resource("feed","read",&[],ty,None);
    let mutation=b.mutation("save",SlotsId(0),ty);
    b.mutation_refreshes(mutation,&[feed]);
    let data:Data=Data{refresh_writers:vec![1],..Default::default()};
    let mut changes=MutationChanges::default();
    for (delta,n) in [(1,2),(-1,1),(-1,0)] {
        changes.adjust_refreshes(&data,b.plan(),0,delta,Some(false)).unwrap();
        assert_eq!(changes.refresh_writers[&0],n);
        assert_eq!(changes.refresh.len(),usize::from(n==0));
    }
    assert!(changes.adjust_refreshes(&data,b.plan(),0,-1,None).is_err());
}
