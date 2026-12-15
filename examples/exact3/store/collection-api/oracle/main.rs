include!(concat!(env!("S"), "/native/collection.rs"));
use exact_collection_api as api;
use api::{FormatRange as R, EvolutionError::*};

fn rng(seed: &mut u64) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed as u32
}

fn main() {
    let mut seed = 0x7d529acab78c87c3;
    for i in 0..10000 {
        let mut pick = || match rng(&mut seed) % 8 {
            0 => u32::MAX,
            1 => rng(&mut seed),
            x => x-2,
        };
        let [a,b,c,d] = [pick(),pick(),pick(),pick()];
        let expected = match R::check_rollback_compatible(R::new(a,b),R::new(c,d)) {
            Ok(()) => 0,
            Err(InvalidRange) => 1,
            Err(RequiresStagedRecovery{previous_max_reader,next_written}) => {
                assert_eq!((previous_max_reader,next_written),(b,d));
                2
            }
            e => panic!("{e:?}"),
        };
        assert_eq!(ffi::ca_rollback(a,b,c,d).unwrap(),expected,"case {i}");
    }
    println!("10000 rollback pairs");
}
