include!("merge_slice.rs");
pub(super) fn held(frozen: bool, from: usize, to: usize) -> Merging {
    Merging {
        frozen,
        from,
        to,
        after: vec![10],
        narrowed: vec![],
        kept: vec![],
    }
}

pub(super) fn cases() {
    merge_slices();
    use super::{case, example};
    use crate::space::literal;
    let lists = vec![Rc::new(vec![
        Part {
            first: vec![2],
            last: vec![5],
            ..Default::default()
        },
        Part {
            first: vec![10],
            last: vec![12],
            ..Default::default()
        },
        Part {
            first: vec![18],
            last: vec![20],
            ..Default::default()
        },
    ])];
    for (i, key) in [0u8, 2, 3, 5, 6, 9, 10, 11, 12, 17, 18, 19, 20, 255]
        .into_iter()
        .enumerate()
    {
        let b = &[key];
        let result = straddling(&lists[0], b);
        case("reclaimboundary", i);
        println!("\tvar state: FixedArray[u32,3]=fixed_new()\n\tvar at: u32=0\n\tlet first: Slice[u8]=b\"\\x02\\x0a\\x12\"\n\tlet last: Slice[u8]=b\"\\x05\\x0c\\x14\"\n\tfor j in 0..<4:\n\t\tlet left=first.tail(at)\n\t\tat=sw_table_search(edit c: state.as_mut_slice(), count: 3, key: {}, found: left.take(1), inclusive: true)\n\t\tif at==SW_NONE:\n\t\t\tif state[1]==0: return {}\n\t\t\tlet right=last.tail(state[1]-1)\n\t\t\treturn sw_slice_crosses(last: right.take(1), boundary: {})=={}\n\treturn false",literal(b),result.is_none(),literal(b),result.is_some());
    }
    for (i, seal) in [0, 1, 15, 16, 17, 31, 32, 1 << 20, u64::MAX]
        .into_iter()
        .enumerate()
    {
        let mut store = example();
        let p = store.parts.as_mut().unwrap();
        p.seal = seal;
        case("reclaimslice", i);
        println!(
            "\tif sw_slice_stop(seal: {seal}, size: 0, entire: false)!={}: return false",
            p.stop()
        );
        for (frozen, from, to) in [(false, 0, 1), (false, 1, 1), (true, 0, 1), (false, 0, 2)] {
            p.merging = Some(held(frozen, from, to));
            let (resume, starts, _, _) = p.merge_begin(
                &lists,
                Job {
                    frozen: false,
                    from: 0,
                    to: 1,
                },
                None,
            );
            println!("\tif sw_slice_resume(frozen: false, prior: {frozen}, start: 0, end: 1, a: {from}, b: {to})!={}: return false",resume.is_some());
            assert_eq!(starts, if resume.is_some() { vec![2] } else { vec![0] });
        }
        println!("\treturn true");
    }
}
