use crate::{chain, k, random, Seed, Seeds};
use std::cell::Cell;

struct Part {
    name: String,
    uses: Vec<((), Option<usize>, ())>,
}
struct Graph {
    infos: Vec<Part>,
    seeds: Seeds,
    nodes: Cell<u64>,
}
impl Graph {
    fn visit(&self) {
        self.nodes.set(self.nodes.get() + 1)
    }
}
include!(env!("ST_CYCLES"));

pub fn record() {
    let mut seed = 82280;
    for count in 0..=20 {
        for mode in 0..5 {
            let mut ends = vec![];
            let mut edges = vec![];
            let mut infos = vec![];
            for i in 0..count {
                let mut uses = vec![];
                for _ in 0..if mode == 0 { 1 } else { random(&mut seed) % 5 } {
                    let j = if mode == 0 {
                        (i + 1) % count
                    } else {
                        random(&mut seed) % (count + 2)
                    };
                    let t = (j < count).then_some(j);
                    uses.push(((), t, ()));
                    edges.push(t.map_or(u32::MAX, |v| u32::try_from(v).unwrap()));
                }
                ends.push(u32::try_from(edges.len()).unwrap());
                infos.push(Part {
                    name: i.to_string(),
                    uses,
                });
            }
            let graph = Graph {
                infos,
                seeds: Seeds((mode == 3).then_some(Seed::ChainCollected)),
                nodes: Cell::new(0),
            };
            let (post, found) = graph.original();
            let mut expected: Vec<u32> = post.into_iter().map(|v| u32::try_from(v).unwrap()).collect();
            for (i, u, text, whole) in found {
                let mut shown = text
                    .split(" > ")
                    .filter_map(|s| s.parse::<u32>().ok())
                    .collect::<Vec<_>>();
                let last = shown.pop().unwrap();
                assert_eq!(shown[0], last);
                expected.extend([u32::try_from(i).unwrap(), u32::try_from(u).unwrap(), u32::try_from(whole).unwrap()]);
                expected.extend(shown);
            }
            let mut got = vec![0; expected.len()];
            let mut work = [0];
            assert_eq!(
                k::st_cycles(&ends, &edges, mode == 3, &mut got, &mut work).unwrap(),
                expected.len() as i64
            );
            assert_eq!(got, expected);
            assert_eq!(work[0], graph.nodes.get());
            let mut data = vec![u8::try_from(count).unwrap(), u8::try_from(edges.len()).unwrap(), (mode == 3) as u8];
            data.extend(work[0].to_le_bytes());
            data.extend(u32::try_from(expected.len()).unwrap().to_le_bytes());
            for v in ends.into_iter().chain(edges).chain(expected) {
                data.extend(v.to_le_bytes())
            }
            for b in data {
                print!("{b:02x}")
            }
            println!();
        }
    }
}
