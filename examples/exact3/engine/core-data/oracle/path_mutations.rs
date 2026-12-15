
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
