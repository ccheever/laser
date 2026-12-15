use crate::{k, random, Seed, Seeds, EXPANSION, INCLUDE_DEPTH, PATHS_HELD};
use std::cell::Cell;
#[derive(PartialEq)]
enum PartKind {
    Scene,
    Prefab,
}
enum Step {
    Key(String, ()),
    Use(usize),
}
#[derive(Default)]
struct Part {
    entities: u64,
    made: u64,
    depth: u32,
    refused: bool,
    held: u64,
    kind: PartKind,
    uses: Vec<(String, Option<usize>, ())>,
    order: Vec<Step>,
    paths: Vec<()>,
}
impl Default for PartKind {
    fn default() -> Self {
        Self::Scene
    }
}
struct Check {
    infos: Vec<Part>,
    seeds: Seeds,
    held: u64,
    visits: Cell<u64>,
}
impl Check {
    fn visit(&self) {
        self.visits.set(self.visits.get() + 1)
    }
}
include!(env!("ST_BOUNDS"));

pub fn run(save: bool) {
    let mut seed = 4192221;
    let mut count = 0;
    for i in 0..if save { 180 } else { 1_000_000 } {
        let flags = i % 4;
        let own = [0, 1, EXPANSION, EXPANSION + 1, u64::MAX][random(&mut seed) % 5];
        let prior = [0, PATHS_HELD - 33, PATHS_HELD, PATHS_HELD + 1][random(&mut seed) % 4];
        let mut root = Part {
            entities: own,
            ..Part::default()
        };
        root.order.push(Step::Key("x".into(), ()));
        let mut steps = vec![0u64, 1, 0, 0];
        let mut edges = vec![];
        let mut children = vec![];
        for j in 0..random(&mut seed) % 6 {
            let child = Part {
                kind: if random(&mut seed) % 2 == 0 {
                    PartKind::Prefab
                } else {
                    PartKind::Scene
                },
                made: [0, 1, 1, 5, EXPANSION, u64::MAX][random(&mut seed) % 6],
                depth: [0, 1, 31, 32, 33][random(&mut seed) % 5],
                refused: random(&mut seed) % 9 == 0,
                held: random(&mut seed) as u32 as u64 % 65536,
                paths: vec![(); random(&mut seed) % 4],
                ..Part::default()
            };
            let target = (random(&mut seed) % 7 != 0).then_some(j + 1);
            let key = "y".repeat(random(&mut seed) % 5);
            edges.extend([
                target.map_or(u32::MAX as u64, |t| t as u64),
                child.made,
                child.depth as u64,
                child.refused as u64,
            ]);
            steps.extend([
                if target.is_none() {
                    3
                } else if child.kind == PartKind::Prefab {
                    2
                } else {
                    1
                },
                key.len() as u64,
                child.paths.len() as u64,
                child.held,
            ]);
            root.order.push(Step::Use(j));
            root.uses.push((key, target, ()));
            children.push(child);
        }
        let mut c = Check {
            infos: std::iter::once(root).chain(children).collect(),
            seeds: Seeds(match flags {
                1 => Some(Seed::IncludeDepthUnchecked),
                2 => Some(Seed::ExpansionUnchecked),
                3 => Some(Seed::PathsUnbounded),
                _ => None,
            }),
            held: prior,
            visits: Cell::new(0),
        };
        let (expected, indices, excess, bytes) = c.reference(0);
        let mut out = [0; 6];
        let mut faults = vec![0; edges.len() / 4];
        let switches = if flags == 3 { 0 } else { flags };
        let n = k::st_expand(own, &edges, switches, &mut out, &mut faults).unwrap();
        assert_eq!(expected, out, "{edges:?} {flags} {own}");
        assert_eq!(indices, &faults[..n as usize], "{edges:?}");
        let mut got = [0; 3];
        assert_eq!(
            k::st_path_charge(&steps, prior, out[2] != 0, flags == 3, &mut got).unwrap(),
            excess,
            "{steps:?} {prior}"
        );
        assert_eq!(bytes, got, "{steps:?} {prior}");
        if save {
            let mut data = vec![flags as u8, u8::try_from(n).unwrap(), excess as u8, u8::try_from(edges.len() / 4).unwrap()];
            for x in [own, prior]
                .into_iter()
                .chain(edges)
                .chain(steps)
                .chain(expected)
                .chain(bytes)
            {
                data.extend(x.to_le_bytes())
            }
            for x in indices {
                data.push(x as u8)
            }
            for x in data {
                print!("{x:02x}")
            }
            println!();
        }
        count += 1;
    }
    if !save {
        println!("{count}")
    }
}
