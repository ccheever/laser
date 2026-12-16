// The native checks complement the three-arm fixture replays. Generate
// equivalent borrowed inputs for the stable operations in the four passes.
use cli_k::{build_advice as advice, collection, lowered, placement, termination};

fn main() {
    let skip = std::env::args().nth(1).unwrap_or_default();
    let mut seed = 107u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as u32
    };
    for i in 0..4096 {
        let n = (next() % 65) as usize;
        let m = (next() % 65) as usize;
        let flags: Vec<_> = (0..n).map(|_| (next() % 2) as u8).collect();
        let graph: Vec<_> = (0..m).map(|_| (next() % 4) as u8).collect();
        let mut output = vec![u32::MAX; n + m];
        let expected: Vec<_> = flags
            .iter()
            .enumerate()
            .filter(|(_, v)| **v == 1)
            .map(|(j, _)| j as u32)
            .chain(
                graph
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| **v == 2)
                    .map(|(j, _)| (n + j) as u32),
            )
            .collect();
        if skip != "views" {
            let size = lowered::cli_analysis_views(&flags, &graph, &mut output).unwrap();
            assert_eq!(size, expected.len() as i64);
        }
        assert_eq!(&output[..expected.len()], expected, "views");

        let first = (next() as usize) % (n + 1);
        let mut original: Vec<_> = (0..n).collect();
        original.retain(|&j| j < first || flags[j] == 0);
        original.extend((0..m).filter(|&j| graph[j] != 0).map(|j| j + n));
        output.fill(u32::MAX);
        if skip != "gather" {
            let count =
                placement::cli_termination_gather(first as u32, &flags, &graph, &mut output)
                    .unwrap();
            assert_eq!(count, original.len() as i64);
        }
        assert!(
            original.iter().zip(&output).all(|(&a, &b)| a == b as usize),
            "gather"
        );

        let mut rank: Vec<_> = (0..m as u32).collect();
        rank.sort_by_key(|&j| graph[j as usize]);
        let mut result = [u32::MAX; 3];
        output.fill(u32::MAX);
        if skip != "advice" {
            assert_eq!(
                advice::cli_advice_publish(i, 37, 83, false, &graph, &mut output, &mut result)
                    .unwrap(),
                0
            );
        }
        if skip == "id" && m > 0 {
            output[0] ^= 1;
        }
        assert_eq!(&result, &[i, 37, 83], "advice");
        assert_eq!(&output[..m], rank, "id");

        let mut cells = [u64::MAX; 13];
        let tag = next() % 2;
        if skip != "collection" {
            assert_eq!(
                collection::cli_collection_finish(0, tag, i, 2, 3, 4, &mut cells).unwrap(),
                0
            );
        }
        assert_eq!(cells[1], tag as u64, "collection");
        if tag == 1 {
            assert_eq!(&cells[8..], &[1, 3, u64::from(i), 2, 4]);
        } else {
            assert_eq!(&cells[8..10], &[u64::from(i), 2]);
        }

        let mut data = [u64::MAX; 8];
        let zero = vec![0; m];
        if skip != "summary" {
            assert!(
                termination::cli_termination_summary(
                    &graph, &zero, &zero, &rank, 0, 17, 21, &mut data
                )
                .unwrap()
            );
        }
        assert_eq!(
            data[1],
            graph.iter().filter(|&&x| x & 1 != 0).count() as u64,
            "summary"
        );
        assert_eq!(data[6], m.saturating_sub(1) as u64);
    }
    println!("4096 cases per operation, seed 107");
}
