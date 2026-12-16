// Minimal field-compatible providers let the original private reducer see bounds
// that the grammar cannot construct directly.
#[derive(PartialEq)]
enum Bound {
    AtMost(u64),
    Unknown,
}
#[derive(PartialEq)]
enum RegionKind {
    Each,
    Other,
}
enum Site {
    RenderRegion(usize),
    Action,
}
struct Row {
    steps: Bound,
    instances: Bound,
    site: Site,
}
struct Maximum {
    maximum: u32,
}
struct Region {
    kind: RegionKind,
}
struct Plan {
    list_maxima: Vec<Maximum>,
    regions: Vec<Region>,
}
impl Plan {
    fn region(&self, i: usize) -> &Region {
        &self.regions[i]
    }
}
struct Check<'a>(&'a [Row]);
impl Check<'_> {
    fn coverage(&self) -> u32 {
        17
    }
    fn iteration_sites(&self) -> usize {
        self.0.len()
    }
    fn bounds(&self) -> &[Row] {
        self.0
    }
}
#[derive(Default)]
struct Termination {
    coverage: u32,
    list_sites: usize,
    list_loops: usize,
    render_loops: usize,
    max_list_steps: u64,
    max_render_rows: u64,
    declared_maxima: usize,
}
include!("summary.rs");

fn main() {
    let mut seed = 767u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed >> 16
    };
    for i in 0..24 {
        let mut tags = vec![];
        let mut steps = vec![];
        let mut instances = vec![];
        let mut rows = vec![];
        let mut regions = vec![];
        for j in 0..i {
            let tag = if j == 0 { 12 } else { (next() % 16) as u8 };
            let n = if j == 0 {
                [0, 1, 65535, 65536, 65537, u64::MAX][i % 6]
            } else {
                next() % 80000
            };
            let count = if i == 1 { u64::MAX } else { next() };
            tags.push(tag);
            steps.push(n);
            instances.push(count);
            regions.push(Region {
                kind: if tag & 8 != 0 {
                    RegionKind::Each
                } else {
                    RegionKind::Other
                },
            });
            rows.push(Row {
                site: if tag & 4 != 0 {
                    Site::RenderRegion(j)
                } else {
                    Site::Action
                },
                steps: if tag & 1 != 0 {
                    Bound::Unknown
                } else {
                    Bound::AtMost(n)
                },
                instances: if tag & 2 != 0 {
                    Bound::Unknown
                } else {
                    Bound::AtMost(count)
                },
            });
        }
        let maxima = vec![0, 1, u32::MAX];
        let plan = Plan {
            regions,
            list_maxima: maxima.iter().map(|&maximum| Maximum { maximum }).collect(),
        };
        let r = summarize(&plan, &Check(&rows));
        let fields = [
            r.coverage.into(),
            r.list_sites as u64,
            r.list_loops as u64,
            r.render_loops as u64,
            r.max_list_steps,
            r.max_render_rows,
            r.declared_maxima as u64,
            21,
        ];
        println!(
            "{}\t{tags:?}\t{steps:?}\t{instances:?}\t{maxima:?}\t{i}\t{fields:?}",
            i + 100
        );
    }
}
