
#[test]
fn pc_contract_checkpoint() {
    use exact_game_core::{Capability, Cost};
    let mut sim = Sim::new::<Scene>((), 42, Identity::default()).unwrap();
    sim.edit(|w| {
        let p = Physics::new(w.capability::<Physics>().key, false);
        assert!(matches!(p.checkpoint_cost(), Cost::Bytes(0)));
        assert!(p.checkpoint().is::<()>());
    });
}

#[test]
fn pc_contract_query() {
    let mut sim = Sim::new::<Scene>((), 42, Identity::default()).unwrap();
    sim.edit(|w| add(w, SHAPES[2], at(0., 0., 0.)));
    sim.step(1);
    sim.edit(|w| {
        let request = Query::OverlapPoint(Vec3::ZERO);
        let (hits, work) = query_counted_in(w, request, QueryFilter::ALL, 1).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(work.refreshed, 0);
        let mut reopened = Physics::new(w.capability::<Physics>().key, false);
        reopened.reopened = true;
        Physics::boundary(&mut reopened, w);
        assert!(!reopened.reopened);
        assert!(reopened.state.0.since.is_some());
    });
}
