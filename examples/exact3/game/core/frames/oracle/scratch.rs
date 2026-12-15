use exact_game_core::data::Writer;
#[derive(Default)]
struct Run { writer: Writer, key_used: usize, key_peak: usize }
fn main() {
    for n in SIZES {
        for retain in [false,true] {
            let large="k".repeat(n);
            let mut run=Run::default();
            let mut released=0;
            for (i,key) in [large.as_str(),"k","k"].into_iter().enumerate() {
                run.writer.clear();
                run.writer.str(key);
                run.key_used=run.writer.as_bytes().len();
                run.key_peak=run.key_peak.max(run.key_used);
                if !retain {
                    RELEASE
                }
                if run.key_peak==0 { released|=1<<i; }
            }
            let small=run.writer.into_bytes().capacity()<=32;
            assert_eq!(small,!retain);
            println!("{n} {retain} {released} {small}");
        }
    }
}
