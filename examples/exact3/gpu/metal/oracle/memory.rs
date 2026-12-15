// Supply deterministic allocatedSize completions to the unchanged memory.rs.
// Include non-owning objects carrying nonzero nominal bytes in each table.
#![allow(non_snake_case)]
use std::collections::BTreeMap;
use std::io::Write;

#[path = "memory.rs"]
mod reference;

type ProtocolObject<T> = T;
trait MTLResource {
    fn allocatedSize(&self) -> usize;
}
// A different value on the second call makes swapped or omitted size
// observations visible even if the resource has the same native identity.
struct Allocation(u64, std::cell::RefCell<Vec<u64>>);
fn allocation(bytes: u64) -> Allocation {
    Allocation(bytes, Default::default())
}
impl MTLResource for Allocation {
    fn allocatedSize(&self) -> usize {
        let mut log = self.1.borrow_mut();
        let value = self.0 + log.len() as u64;
        log.push(value);
        value as usize
    }
}
impl Allocation {
    fn currentAllocatedSize(&self) -> usize {
        self.allocatedSize()
    }
    fn held_bytes(&self) -> u64 {
        self.0
    }
    fn idle_bytes(&self) -> u64 {
        self.0
    }
}
struct TextureData {
    raw: Box<Allocation>,
}
enum Object {
    Buffer(Box<Allocation>),
    Texture(TextureData),
    View,
}
struct Flight {
    transfers: Allocation,
}
struct Layer {
    snapshot: Option<Box<Allocation>>,
}
struct MetalDevice {
    raw: Allocation,
    resources: BTreeMap<u32, Object>,
    belt: Allocation,
    indirect: Allocation,
    flight: Vec<Flight>,
    retired: Vec<(u64, Object)>,
    layers: BTreeMap<u32, Layer>,
    zeros: Box<Allocation>,
}

fn object(kind: u32, bytes: u64) -> Object {
    match kind {
        0 => Object::Buffer(Box::new(allocation(bytes))),
        1 => Object::Texture(TextureData {
            raw: Box::new(allocation(bytes)),
        }),
        _ => Object::View,
    }
}

#[test]
fn memory() {
    let mut file = super::gm_oracle::vector_file("memory.tsv");
    let mut seed = 0xab0a712bff45;
    for n in 0..40 {
        let mut rows = vec![
            (0, 0, u64::MAX - 1),
            (2, 0, 0x100000000 + n as u64),
            (3, 0, 99),
            (7, 0, u64::MAX),
        ];
        let mut d = MetalDevice {
            raw: allocation(rows[0].2),
            resources: BTreeMap::new(),
            belt: allocation(rows[1].2),
            indirect: allocation(rows[2].2),
            flight: Vec::new(),
            retired: Vec::new(),
            layers: BTreeMap::new(),
            zeros: Box::new(allocation(rows[3].2)),
        };
        for i in 0..n {
            let k = i % 4;
            let [a, b, c, e] = std::array::from_fn(|_| super::gm_oracle::rng(&mut seed) >> 7);
            d.resources.insert(i, object(k, a));
            d.retired.push((i.into(), object(k, b)));
            d.flight.push(Flight {
                transfers: allocation(c),
            });
            let snap = (i % 2 == 0).then(|| Box::new(allocation(e)));
            d.layers.insert(i, Layer { snapshot: snap });
            rows.extend([(1, k, a), (5, k, b), (4, 0, c)]);
            rows.push((6, if i % 2 == 0 { 1 } else { 2 }, e));
        }
        let m = d.memory();
        let mut values = vec![
            m.device,
            m.textures,
            m.buffers,
            m.belt_idle,
            m.in_flight,
            m.retired,
            m.snapshots,
            m.zeros,
        ];
        for table in [1, 0, 2, 3, 4, 5, 6, 7] {
            let mut retired = d.retired.iter();
            for &(source, kind, bytes) in &rows {
                if source == table {
                    values.extend([source as u64, 1, kind as u64, bytes]);
                    if table == 5 {
                        let (_, object) = retired.next().unwrap();
                        let allocation = match object {
                            Object::Buffer(b) => b,
                            Object::Texture(t) => &t.raw,
                            Object::View => continue,
                        };
                        let log = allocation.1.borrow();
                        assert_eq!(log.len(), 2);
                        assert_eq!(log[0], bytes);
                        values.extend([10 + kind as u64, 1, kind as u64, log[1]]);
                    }
                }
            }
            if matches!(table, 1 | 4 | 5 | 6) {
                values.extend([table as u64, 0, 0, 0]);
            }
        }
        writeln!(
            file,
            "{}",
            values
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        )
        .unwrap();
    }
}
