#[cfg(not(content_adapter))]
use self::rows as harvest_rows;

#[cfg(content_adapter)]
fn harvest_rows(n: u32, changed: Option<u32>) -> Rc<LookRows> {
    let entries = (0..n - 1)
        .map(|i| (KEYS[1 + i as usize], i + u32::from(changed == Some(i))))
        .chain([("global", 0)]);
    Rc::new(LookRows::styles(entries, |value| Style { value }).unwrap())
}

pub fn harvest() {
    for n in [8, 64] {
        let mut sim = Sim::new::<Picture>(n, 1, Identity::default()).unwrap();
        let initial = harvest_rows(n, None);
        sim.lend_look_rows(initial.clone());
        let first = sim.present(&Settings::default());
        let next = harvest_rows(n, Some(n / 2));
        sim.lend_look_rows(next.clone());
        let changed = sim.present(&Settings::default());
        assert_eq!(changed.changed, 1);
        let equal = sim.present(&Settings::default());
        println!(
            "rows {n} {} {} {} {} {} {}",
            first.scopes_rerun,
            changed.scopes_rerun,
            equal.scopes_rerun,
            next.work().0,
            initial.work().0,
            super::hex(
                &data::encode(
                    &KEYS[..n as usize]
                        .iter()
                        .map(|s| s.to_string())
                        .collect::<Vec<_>>()
                )[4..]
            )
        );
    }
    let mut held = LookRows::default();
    let a = "k123e9a837ed6c9ad";
    let b = "k20f3c45db681bbef";
    held.set(a, Style { value: 1 });
    let refusal = catch_unwind(AssertUnwindSafe(|| held.set(b, Style { value: 2 }))).is_err();
    println!("collision {a} {b} {refusal}");
}
