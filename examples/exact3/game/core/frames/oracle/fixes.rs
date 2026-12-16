fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut origin = Sim::new::<Conflicting<true>>((), 1, Identity::default()).unwrap();
    origin.present(&Settings::default());
    let owner = origin.looks().instances::<Seen>().next().unwrap().0;
    let Owner::Instance { scope: (i, j), key } = owner else { unreachable!() };
    println!("{i} {j}|{key:?}");
    let mut mixed = Sim::new::<MixedInstance>((), 1, Identity::default()).unwrap();
    let mut entity = Sim::new::<Duplicates>((), 1, Identity::default()).unwrap();
    println!("mixed {}", catch_unwind(AssertUnwindSafe(|| mixed.present(&Settings::default()))).is_err());
    println!("entity {}", catch_unwind(AssertUnwindSafe(|| entity.present(&Settings::default()))).is_err());
    for full in [false, true] {
        for seed in [false, true] {
            if full && seed { continue }
            for remove in [false, true] {
                println!("false {full} {seed} {remove} {}", duplicate::<false>(full, seed, remove));
                println!("true {full} {seed} {remove} {}", duplicate::<true>(full, seed, remove));
            }
        }
    }
}
