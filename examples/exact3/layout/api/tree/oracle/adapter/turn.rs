// The reference body is extracted verbatim from the pinned SimpleTree.
use exact_layout::*;

#[cfg(stock)]
struct Counter {turn:Epoch}
#[cfg(stock)]
include!("counter.rs");

fn main() {
    std::panic::set_hook(Box::new(|info|{
        println!("{}",info.payload_as_str().unwrap_or("<non-string>"));
        std::process::exit(77);
    }));
    let start=std::env::args().nth(1).unwrap().parse::<u64>().unwrap();
    #[cfg(stock)]
    let mut counter=Counter{turn:Epoch(start)};
    #[cfg(stock)]
    let value=counter.begin_turn();
    #[cfg(not(stock))]
    let value={
        let mut t=SimpleTree::default();
        t.seed_turn_for_probe(start);
        TreeMutations::begin_turn(&mut t)
    };
    println!("{}",value.0);
}
