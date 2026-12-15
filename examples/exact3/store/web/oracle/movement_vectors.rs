include!("transfer_vectors.rs");
include!("victim_vectors.rs");
pub(super) fn cases() {
    victim_vectors();
    transfer_vectors();
    use super::{case, example, RunFile};
    let mut store = example();
    let p = store.parts.as_mut().unwrap();
    for (i, (seal, parts)) in [
        (160, vec![(5, vec![10, 20, 1, 20])]),
        (160, vec![(4, vec![31]), (17, vec![]), (6, vec![5, 7, 21])]),
        (320, vec![(7, vec![20, 20, 20]), (3, vec![1])]),
        (16, vec![(2, vec![5, 5, 5])]),
        (160, vec![(10, vec![15]), (5, vec![10])]),
        (160, vec![(12, vec![])]),
    ]
    .into_iter()
    .enumerate()
    {
        p.seal = seal;
        let (r, slices) = p.plan(&parts);
        let stop = p.stop();
        case("nativeworkplan", i);
        println!("\tvar state: FixedArray[u64,4]=fixed_new()");
        for (length, values) in parts {
            for value in values {
                println!("\tif not sw_move_step(edit work: state.as_mut_slice(), stop: {stop}, length: {length}, value: {value}, finish: false): return false");
            }
            println!("\tif not sw_move_step(edit work: state.as_mut_slice(), stop: {stop}, length: {length}, value: 0, finish: true): return false");
        }
        println!("\treturn state[0]=={r} and state[2]=={slices}");
    }
    let mut i = 0;
    for serving in [false, true] {
        for (used, referenced, known) in [
            (0, 0, 0),
            (1, 0, 0),
            (4096, 4096, 0),
            (4097, 4096, 0),
            (8192, 4096, 0),
            (8192, 4097, 0),
            (8192, 6144, 0),
            (8192, 6145, 0),
            (1 << 20, 0, 0),
            (8 << 20, 2 << 20, 0),
            (100 << 20, 80 << 20, 0),
            (20 << 20, 1 << 20, 0),
            (41 << 20, 1 << 20, 0),
            (1024, 1024, 64 << 20),
            (1 << 20, 1000, 16 << 20),
            (100 << 20, 100 << 20, 0),
            (160 << 20, 128 << 20, 0),
        ] {
            p.serving = serving;
            p.seal = 16 << 20;
            let file = RunFile {
                number: 9,
                values: true,
                end: used + UNIT,
                referenced,
                ..Default::default()
            };
            p.files.insert(9, file);
            p.allocations.borrow_mut().insert(9, known);
            let physical = p.allocated(&file);
            let scale = p.least_dead().1;
            let candidate = p.candidates().next().is_some();
            let rest = p.rest_allowance(referenced);
            let binds = p.binds();
            case("nativeworkmove", i);
            i += 1;
            println!(
                "\tif sw_move_allocated(used: {used}, known: {known})!={physical}: return false"
            );
            for light in [false, true] {
                println!("\tif sw_move_over(physical: {physical}, referenced: {referenced}, light: {light})!={}: return false",p.over(light));
            }
            println!("\tif sw_move_rest(seal: {}, referenced: {referenced}, flat: false)!={rest}: return false",p.seal);
            println!("\tif sw_move_scale(binds: {binds}, serving: {serving}, flat: false, fullest: false)!={scale}: return false");
            println!("\tif sw_move_candidate(used: {used}, referenced: {referenced}, scale: {scale}, values: true)!={candidate}: return false");
            for busy in [false, true] {
                p.values_stalled = busy;
                println!("\tif sw_move_owed(used: {used}, referenced: {referenced}, seal: {}, allowance: {rest}, busy: {busy}, active: false, serving: {serving}, binds: {binds}, candidate: {candidate}, flat: false)!={}: return false",p.seal,p.values_owed());
            }
            p.values_stalled = false;
            println!("\treturn true");
        }
    }
}
