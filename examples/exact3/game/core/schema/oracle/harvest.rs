include!(concat!(env!("RUST_TREE"), "/game/core/tests/description.rs"));

struct Policy<const HZ: u32, const ROWS: usize>;
impl<const HZ: u32, const ROWS: usize> Game for Policy<HZ, ROWS> {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().hz(HZ).page_rows(ROWS)
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn policy<const HZ: u32, const ROWS: usize>() {
    let code = match Sim::new::<Policy<HZ, ROWS>>((), 0, Identity::default()) {
        Ok(_) => 0,
        Err(SimError::Shape { what: "a tick rate is at least one tick a second" }) => 1,
        Err(SimError::Shape { what: "a page holds 64 or 512 rows" }) => 2,
        _ => panic!("unexpected admission"),
    };
    println!("policy {HZ} {ROWS} {code}");
}

fn main() {
    let d = Sim::describe::<Unconstructible>();
    policy::<0, 0>();
    policy::<0, 64>();
    policy::<1, 63>();
    policy::<1, 64>();
    policy::<1, 65>();
    policy::<60, 511>();
    policy::<60, 512>();
    policy::<60, 513>();
    policy::<60, 4294967360>();
    policy::<{u32::MAX}, 64>();
    println!("hz {}", d.tick_rate);
}
