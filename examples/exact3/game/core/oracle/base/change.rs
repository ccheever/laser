include!("hinted.rs");

fn main() {
    let mut sim = Sim::new::<Hinted>(0, 1, Identity::default()).unwrap();
    for (n, (order, since)) in [(0, 0), (1, 0), (2, 2), (2, 0), (2, 4)].into_iter().enumerate() {
        sim.edit(|world| {
            world.resource_mut::<Order>().0 = order;
            if n == 4 {
                world.query::<&mut Value>().for_each(|mut v| {
                    if v.0 == 1 { v.0 = 3; }
                });
            }
        });
        sim.present(&Settings::default());
        let looks = sim.looks();
        for change in looks.changes(since) {
            let instance = matches!(change.owner(), Owner::Instance { .. });
            if instance != (n < 4) { continue; }
            let direct = change.value::<Seen>();
            let searched = looks.row::<Seen>(change.owner());
            let tag = match change.change() {
                Change::Added => 1,
                Change::Changed => 2,
                Change::Removed => 3,
            };
            for v in [instance as u32, tag, (change.look() == Seen::ID) as u32,
                      direct.map_or(0, |(x, _)| x.0),
                      direct.and_then(|(_, b)| b).map_or(0, |x| x.0),
                      searched.map_or(0, |(x, _)| x.0)] {
                println!("{v}");
            }
        }
    }
}
