use exact_game_core::*;
#[derive(Clone, Copy, Data)]
struct Sample([u8; 4]);
impl AsRef<[u8]> for Sample {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}
#[derive(Clone, Copy, Data)]
struct Source([u8; 4]);
impl AsRef<[u8]> for Source {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}
#[derive(Clone, Copy, Data)]
struct Calculated(u32);
#[derive(Clone, Copy, Data)]
struct Next(u32);
#[derive(Clone, Copy)]
struct Output;
impl Rebuild for Output {
    const READS: &'static [u64] = &[Source::ID];
    fn rebuild(_: &mut World, _: Cleared<'_>) {}
}
components! { saved: [Sample], resources: [Source, Calculated, Next], derived: [Output] }
struct Example;
impl Game for Example {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(list())
    }
    fn setup(w: &mut World, _: &()) {
        w.insert_resource(Source([1; 4]));
        schema_digest::<Source>(w);
        let e = w.spawn(Sample(2u32.to_le_bytes()));
        schema_marks::<Sample>(w, e);
    }
    fn tick(_: &mut World, _: &Input, _: &()) {}
}
struct Local;
impl engine::DerivedCapability for Local {
    const NAME: &'static str = "local";
    fn invalidate(&mut self) {}
}
struct Arguments;
impl Game for Arguments {
    type Args = u32;
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &u32) {}
    fn tick(_: &mut World, _: &Input, _: &u32) {}
}
fn main() {
    schema_args::<Arguments>();
    let r = Registration::new();
    println!("default {}", r.tick_rate());
    let r = r.hz(31);
    println!("settings {}", r.tick_rate());
    let r = r.list(list());
    println!("lists {}", r.lists().len());
    if r.lists().len() != 2 {
        return;
    }
    let inputs = r
        .clone()
        .supplied::<Next>(|item, _| Ok(item))
        .computed::<Calculated, ()>(|_| Calculated(1))
        .supplied::<Source>(|item, _| Ok(item));
    println!("supplied {:?}", inputs.supplied_ids().collect::<Vec<_>>());
    println!("saved {}", r.saved_column(Sample::ID).is_some());
    let mut dst = data::Writer::new();
    let result = r.read_rows(Sample::ID, 1, &7u32.to_le_bytes(), &mut dst);
    println!("rows {result:?} {:?}", dst.as_bytes());
    println!("message {}", SimError::DuplicateList { name: "test" });
    println!("cost {:?}", Local.checkpoint_cost());
    schema_observe(r, Sample::ID, Source([0, 255, 31, 1]));
    if let Ok(mut sim) = Sim::new::<Example>((), 1, Identity::default()) {
        let child = sim.edit(|world| {
            let mut local = Transform::default();
            local.0.translation.x = 1.;
            let parent = world.spawn((local,));
            let child = world.spawn((Transform::default(),));
            world.set_parent(child, Some(parent)).unwrap();
            child
        });
        sim.rebuild_derived();
        let count = sim
            .world()
            .query::<&WorldPose>()
            .iter()
            .filter(|(e, pose)| *e == child && pose.0.translation.x == 1.)
            .count();
        println!("inherited {count}");
    } else {
        println!("setup refused");
    }
}
