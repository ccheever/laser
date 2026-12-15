
struct Unlisted;
stateless!(Unlisted, "unlisted");

#[test]
fn missing_capability() {
    let mut sim = hooked();
    sim.edit(|world| {
        for write in [false, true] {
            let payload = catch_unwind(AssertUnwindSafe(|| {
                if write {
                    let _ = world.capability_mut::<Unlisted>();
                } else {
                    let _ = world.capability::<Unlisted>();
                }
            })).expect_err("missing capability accepted");
            let name = std::any::type_name::<Unlisted>();
            let expected = format!("the capability `{name}` is not registered; add it to the game's registration");
            assert_eq!(payload.downcast_ref::<String>(), Some(&expected));
        }
    });
}
