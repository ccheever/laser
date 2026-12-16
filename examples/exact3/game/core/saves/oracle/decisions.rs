// Two distinct ids and names make both the failing row and its schema slot observable.
use exact_game_core::{
    components, Data, Game, Identity, Input, LoadError, Registration, Sim, World,
};
#[derive(Clone, Copy, Data)]
struct Left(u8);
#[derive(Clone, Copy, Data)]
struct Right(u8);
components! { resources: [Left, Right] }

struct Pair;
impl Game for Pair {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(list())
    }
    fn setup(w: &mut World, _: &()) {
        w.insert_resource(Left(13));
        w.insert_resource(Right(42));
    }
    fn tick(_: &mut World, _: &Input, _: &()) {}
}
fn main() {
    let mut sim = Sim::new::<Pair>(
        (),
        3,
        Identity {
            logic: 7,
            content: 9,
        },
    )
    .unwrap();
    sim.step(2);
    let bytes = sim.save();
    let mut ids: Vec<_> = list().resources.iter().map(|r| (r.id, r.name)).collect();
    ids.sort_unstable();
    for (id, name) in ids {
        println!("resource {id} {name}");
    }
    println!("hash {}", sim.hash());
    let h = Sim::inspect(&bytes).unwrap();
    println!("inspect {} {}", h.identity.logic, h.tick.0);
    match Sim::load::<Pair>(&bytes) {
        Ok(mut s) => {
            let tick = s.tick().0;
            s.edit(|w| {
                println!(
                    "load {} {} {}",
                    tick,
                    w.try_resource::<Left>().map_or(0, |v| v.0),
                    w.try_resource::<Right>().map_or(0, |v| v.0)
                )
            })
        }
        Err(LoadError::UnknownResource { id }) => println!("unknown {id}"),
        Err(LoadError::ResourceClass {
            id,
            name,
            saved_content,
        }) => println!("class {id} {name} {saved_content}"),
        Err(e) => println!("error {e:?}"),
    }
}
