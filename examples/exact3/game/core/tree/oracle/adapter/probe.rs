#![allow(dead_code, unused_macros)]
include!("fixtures.rs");

fn word(e: Option<Entity>) -> u64 {
    e.map_or(u64::MAX, |v| v.index as u64 | (v.generation as u64) << 32)
}
include!("validation.rs");
include!("edges.rs");

fn main() {
    validation();
    // Check poses_marked before and after the step, including a removal.
    let mut sim = forest(10).unwrap();
    let ids = entities(&sim);
    let since = sim.world().revision();
    println!("{:?}", sim.world().poses_marked(since).collect::<Vec<_>>());
    sim.edit(|w| {
        let bare = w.spawn((Node(4),));
        println!("{:?}", w.pose_now(bare));
        w.set_parent(ids[1], None).unwrap();
        w.set_parent(ids[2], Some(ids[0])).unwrap();
        w.remove::<Transform>(ids[3]);
        w.despawn(ids[6]);
        for &e in &ids {
            println!("{:?}", w.pose_now(e).map(pose_words));
        }
    });
    let changes = sim.world().poses_marked(since).collect::<Vec<_>>();
    println!("{changes:?}");
    assert!(changes.iter().any(|(_, present)| *present));
    assert!(changes.iter().any(|(_, present)| !*present));
    let now = sim.world().revision();
    println!("{:?}", sim.world().poses_marked(now).collect::<Vec<_>>());
    for id in ids {
        let view = sim.world();
        println!(
            "{:?} {:?} {:?}",
            view.parent(id),
            view.children(id).collect::<Vec<_>>(),
            view.descendants(id).collect::<Vec<_>>()
        );
    }
    println!("{:?}", sim.hier_work());

    // The parentless fault is otherwise only used by browser trials.
    let mut alone = empty(Some(Seed::Hier(HierFault::CopyParentless))).unwrap();
    alone.reset_counters();
    alone.edit(|w| w.spawn((Transform(Pose::IDENTITY), Node(5))));
    let bytes = alone.counters().derived_bytes_written();
    assert!(bytes > 0);
    println!("derived {bytes}");
    edges();
    codec();
}
