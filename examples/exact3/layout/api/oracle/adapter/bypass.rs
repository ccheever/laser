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
