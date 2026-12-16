fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let checked = std::env::args().nth(1).unwrap()=="yes";
    let mut cases=0;
    for prior in [0, usize::MAX-1, usize::MAX] {
        for amount in [0,1,2,usize::MAX] {
            let from_rust=reference::probe(prior,amount);
            let from_k=subject::probe(prior,amount);
            assert_eq!(from_rust,from_k);
            assert_eq!(from_rust.0.is_none(),checked && prior.checked_add(amount).is_none());
            if from_rust.0.is_none() { assert_eq!(from_rust.1,prior); }
            cases+=1;
        }
    }
    println!("{cases}");
}
