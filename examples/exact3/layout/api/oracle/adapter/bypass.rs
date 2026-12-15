// Compile once against the unmodified crate and once against the audit
// binding. Reuse the stock release-queue fixture and its exact drop trace.
use exact_layout::no_std_collections::{DefaultHasher, HashMap};
use exact_layout::*;
use std::hash::Hasher;

#[allow(dead_code)]
mod retirement {
    include!("../storage/session.rs");

    pub fn trace() -> Vec<u8> {
        let mut out = Vec::new();
        drops(&mut out);
        out
    }
}

struct Fixed;

impl MeasureLeaf for Fixed {
    fn measure(&self, _: [Option<LayoutUnit>; 2]) -> Result<LeafMetrics, LeafFailure> {
        Ok(LeafMetrics::fixed([LayoutUnit::from_raw(71); 2]))
    }
}

fn main() {
    fragment_owners();
    held_counts();
    accepted_roots();
    let host = HostBlock::measure(&Fixed, [HostAxis::Definite; 2]).unwrap();
    let root = host
        .root_style(&BoxStyle::default(), &CalcTable::default())
        .unwrap();
    println!("{}", root.position as u32);

    let mut hash = DefaultHasher::new();
    println!("{}", hash.finish());
    hash.write(b"layout");
    println!("{}", hash.finish());

    let key = NodeKey {
        index: 51,
        generation: 7,
    };
    let mut marks = NodeMarks::default();
    println!("{} {}", marks.insert(key), marks.contains(&key));
    let mut table = Pages::default();
    table.insert(key, 73);
    println!("{} {:?}", table.len(), table.iter().collect::<Vec<_>>());
    println!("{:?}", table.remove(&key));
    println!("{:?}", retirement::trace());

    let mut map = HashMap::new();
    println!("{}", map.is_empty());
    map.insert(1u32, 99u32);
    map.insert(2, 15);
    map.reserve(128);
    println!("{} {:?} {}", map.len(), map.get(&1), map == map.clone());
    println!("{}", map.iter().map(|(_, v)| *v).sum::<u32>());
    println!("{:?} {:?}", map.remove(&2), map.get(&2));
    let mut entries = map.into_iter();
    println!("{:?} {:?}", entries.size_hint(), entries.next());

    #[cfg(bypass)]
    exact_layout::audit_storage();
}

// The stock and adapted executables emit the full sequence, including
// iteration order and every returned value. Only their storage differs.
fn accepted_roots() {
    use Solver::*;
    #[cfg(bypass)]
    let mut table = AcceptedRoots::default();
    #[cfg(not(bypass))]
    let mut table = Pages::<(SpaceId, Solver, FragmentId)>::default();
    let node = |i: u32| NodeKey {
        index: i.wrapping_mul(65537),
        generation: [0, 1, 0x80000000, u32::MAX][(i >> 7) as usize & 3],
    };
    for pass in 0..2u32 {
        for i in 0..520u32 {
            let key = node(i);
            let root = (
                SpaceId(i ^ pass),
                [Block, Flex, Grid, Table, Sticky, Columns, Shapes, Balance][i as usize & 7],
                FragmentId(i * 7),
            );
            assert_eq!(table.insert(key, root), None);
            assert!(table.contains_key(&key));
            if i % 3 == 0 {
                let other = (SpaceId(u32::MAX), Balance, FragmentId(u32::MAX));
                let old = table.insert(key, other).unwrap();
                assert_eq!(old, root);
                assert_eq!(table.insert(key, old), Some(other));
            }
            println!("{:?}", table.get(&key));
            if i % 5 == 0 {
                assert_eq!(table.remove(&key), Some(root));
                assert_eq!(table.remove(&key), None);
                assert!(!table.contains_key(&key));
            }
        }
        #[cfg(not(bypass))]
        let entries = table.iter().map(|(bits, value)| {
            (
                NodeKey {
                    index: bits as u32,
                    generation: (bits >> 32) as u32,
                },
                *value,
            )
        });
        #[cfg(bypass)]
        let entries = table.nodes();
        println!("{:?}", entries.collect::<Vec<_>>());
        for _ in 0..416 {
            println!("{:?}", table.pop().unwrap());
        }
        assert!(table.pop().is_none());
    }
}

fn held_counts() {
    #[cfg(bypass)]
    let mut table = HeldCounts::default();
    #[cfg(not(bypass))]
    let mut table = Pages::<u32>::default();
    for pass in 0..2 {
        for i in 0..513u32 {
            let key = NodeKey {
                index: i.wrapping_mul(1234567),
                generation: (i << 27) | pass,
            };
            for _ in 0..=i % 5 {
                #[cfg(bypass)]
                table.add(key);
                #[cfg(not(bypass))]
                {
                    *table.get_or_insert_with(key, || 0) += 1;
                }
            }
            assert!(table.contains_key(&key));
            for _ in 0..i % 4 {
                #[cfg(bypass)]
                table.subtract(key);
                #[cfg(not(bypass))]
                if let Some(n) = table.get_mut(&key) {
                    *n -= 1;
                    if *n == 0 {
                        table.remove(&key);
                    }
                }
            }
            println!("{}", table.contains_key(&key));
        }
        #[cfg(not(bypass))]
        let entries = table.iter().map(|(bits, value)| {
            (
                NodeKey {
                    index: bits as u32,
                    generation: (bits >> 32) as u32,
                },
                *value,
            )
        });
        #[cfg(bypass)]
        let entries = table.nodes();
        println!("{:?}", entries.collect::<Vec<_>>());
        while let Some(n) = table.pop() {
            println!("{n}");
        }
    }
}

fn fragment_owners() {
    #[cfg(bypass)]
    let mut owners = exact_layout::no_std_collections::FragmentOwners::default();
    #[cfg(not(bypass))]
    let mut owners = HashMap::<FragmentId, usize>::default();
    for pass in 0..3 {
        for n in 0..144u32 {
            let id = FragmentId((n ^ pass).wrapping_mul(0x9e3779b9));
            for _ in 0..=n % 5 {
                #[cfg(bypass)]
                owners.hold(id);
                #[cfg(not(bypass))]
                {
                    *owners.entry(id).or_default() += 1;
                }
            }
        }
        for n in (0..160u32).step_by(3) {
            let id = FragmentId((n ^ pass).wrapping_mul(0x9e3779b9));
            #[cfg(bypass)]
            let value = owners.take(id);
            #[cfg(not(bypass))]
            let value = owners.remove(&id).unwrap_or(0);
            println!("{id:?} {value}");
        }
        #[cfg(bypass)]
        let mut missing: Vec<_> = owners.entries().collect();
        #[cfg(not(bypass))]
        let mut missing: Vec<_> = owners.iter().map(|(&id, &n)| (id, n)).collect();
        missing.sort();
        println!("{missing:?}");
    }
}
