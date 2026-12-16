// A registered Table and Seen plus a supplied immutable Blob. A live
// primary contact survives save, reported load and a second save.
use exact_game_core::*;
#[derive(Clone, Data)]
struct Table {
    #[data(owned)]
    rows: Vec<f32>,
}
#[derive(Clone, Data)]
#[data(name = "content-lifecycle.Blob")]
struct Blob(#[data(owned)] Vec<u8>);
#[derive(Clone, Copy, Data)]
struct Seen(u8);
components! { resources: [Table,Blob,Seen] }
struct Sample;
impl Game for Sample {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
            .list(list())
            .supplied::<Blob>(|x, _| Ok(x))
    }
    fn setup(w: &mut World, _: &()) {
        w.insert_resource(Table {
            rows: vec![0.5, -0., f32::from_bits(0x7f800123)],
        });
        w.insert_resource(Seen(33));
    }
    fn tick(_: &mut World, _: &Input, _: &()) {}
}
fn main() {
    let source = Content::default();
    let digest = source.add(data::encode(&Blob(vec![17; 3])));
    let mut sim = Sim::new_with::<Sample>(
        (),
        7,
        Identity {
            logic: 3,
            content: 4,
        },
        &source,
        &[(Blob::ID, digest)],
    )
    .unwrap();
    sim.input(InputEvent {
        at: Tick(0),
        player: Player(2),
        kind: InputKind::Pointer(Pointer {
            position: [81, -9],
            view_size: [64, 64],
            view: 5,
            phase: PointerPhase::Down,
            ray: None,
        }),
    })
    .unwrap();
    sim.step(1);
    let bytes = sim.save();
    println!("{bytes:02x?}");
    println!("digest {digest}");
    match Sim::load_reported_with::<Sample>(&bytes, Some(&source)) {
        Ok((s, _)) => println!(
            "loaded {} {} {:02x?}",
            s.world().resource::<Seen>().0,
            s.world().resource::<Blob>().0.len(),
            s.save()
        ),
        Err(e) => println!("refused {e}"),
    }
}
