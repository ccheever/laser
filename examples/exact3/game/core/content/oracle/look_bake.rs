pub fn harvest() {
    macro_rules! game {
        ($m:ident) => {{
            let mut sim = Sim::new::<$m::Picture>((), 1, Identity::default()).unwrap();
            sim.present(&Settings::default());
            let v = sim.looks().instances::<$m::Drawn>().next().unwrap().1 .0;
            let desc = $m::Listed::bake().unwrap().description();
            println!("bake {desc} {v}");
        }};
    }
    game!(first);
    game!(second);
    let b = Finalized::bake().unwrap().description();
    let base = authoring::describe::<Undeclared, ()>().unwrap();
    let finalized = authoring::describe::<AssetGame, Finalized>().unwrap();
    super::describe(&finalized);
    println!(
        "asset {b} {} {} {}",
        finalized.digest(),
        base.digest(),
        super::hex(&finalized.export())
    );
    let mut sim = Sim::new::<Undeclared>((), 1, Identity::default()).unwrap();
    let mut rows = LookRows::default();
    rows.set("clear", Extra { value: 17 });
    rows.set("written", Extra { value: 29 });
    sim.lend_look_rows(std::rc::Rc::new(rows));
    sim.present(&Settings::default());
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        sim.present(&Settings {
            dark: true,
            ..Default::default()
        })
    }))
    .unwrap_err();
    super::look_error(refused.downcast_ref::<data::refusal::Fragment>().unwrap());
    println!(
        "undeclared {}",
        refused
            .downcast_ref::<data::refusal::Fragment>()
            .unwrap()
            .data
            .code
    );
}

struct Duplicate;
impl Authored for Duplicate {
    fn list(to: &mut impl Listing) {
        to.looks::<Extra>();
        to.looks::<Extra>();
    }
}
struct NonRecord;
impl Authored for NonRecord {
    fn list(to: &mut impl Listing) {
        to.params::<u32>(|| 0);
    }
}
pub fn listing() {
    let bad = authoring::describe::<Undeclared, NonRecord>().unwrap_err();
    let twice = authoring::describe::<Undeclared, Duplicate>().unwrap_err();
    println!(
        "listing_text {} {} {} {}",
        super::hex(std::any::type_name::<u32>().as_bytes()),
        super::hex(bad.as_bytes()),
        super::hex(std::any::type_name::<Extra>().as_bytes()),
        super::hex(twice.as_bytes())
    );
    let good = authoring::describe::<Undeclared, Declared>().is_ok();
    println!(
        "eligibility {} {} {}",
        bad.contains("not a record"),
        twice.contains("listed twice"),
        good
    );
}

// Same baked asset, once with its matching Game and once with a game
// which does not include that asset in its final description.
pub fn mismatch() {
    let found = Finalized::bake().unwrap().description();
    let expected = authoring::describe::<Undeclared, Finalized>()
        .unwrap()
        .digest();
    let accepted = authoring::look_bake::<AssetGame, Finalized>()
        .unwrap()
        .is_some();
    let code = match authoring::look_bake::<Undeclared, Finalized>() {
        Err(e) => e.data.code,
        Ok(_) => "accepted",
    };
    println!("bake_guard {found} {expected} {accepted} {code}");
}
