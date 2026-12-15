#![allow(dead_code, unused_macros)]
include!("fixtures.rs");

// The hierarchy suite does not call poses_marked. Check the iterator
// before and after the step, including an entry whose pose was removed.
fn main() {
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
}
