mod pg {
    include!(concat!(env!("D"), "/k/pg.rs"));
}
#[link(name = "pg", kind = "static")]
extern "C" {}

const BANK: usize = u32::MAX as usize;

fn initial_words([n, arg, kinds, faces]: [usize; 4]) -> Option<u32> {
    std::num::NonZeroU32::new(
        pg::pg_initial(
            n as u64,
            arg as u64,
            kinds as u64,
            faces as u64,
            BANK as u32,
        )
        .unwrap(),
    )
    .map(|v| v.get())
}

#[cfg(test)]
fn grow(words: u32, minimum: u32) -> Option<u32> {
    std::num::NonZeroU32::new(pg::pg_grow(words, minimum).unwrap()).map(|v| v.get())
}
