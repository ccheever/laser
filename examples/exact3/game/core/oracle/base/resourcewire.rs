#![allow(dead_code, unused_imports)]
use exact_game_core::data::{Reader, Writer, DecodeError};
mod table {
    include!("table.rs");
    pub fn exercise() {
        let list = list();
        let mut bytes = vec![6,0,0,0];
        for bits in [0x7f801234u32,0x80000000,0x00000000,0xff800000,0x3fc00000,0xffe00001] {
            bytes.extend_from_slice(&bits.to_le_bytes());
        }
        super::exercise(&list.resources[0], 1, bytes, |a| {
            let item = a.downcast_ref::<Table>().unwrap();
            item.rows.iter().fold(0u64, |v,x| v.wrapping_mul(257).wrapping_add(u64::from(x.to_bits())))
        });
    }
}
mod supplied {
    include!("resource_blob.rs");
    pub fn exercise() {
        let list = list();
        super::exercise(&list.resources[0], 2, encode(&Blob(vec![255,0,64,5])), |a| {
            super::hash(&a.downcast_ref::<Blob>().unwrap().0)
        });
        super::exercise(&list.resources[1], 3, encode(&Seen(232)), |a| {
            u64::from(a.downcast_ref::<Seen>().unwrap().0)
        });
    }
}
fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0u64, |v,b| v.wrapping_mul(257).wrapping_add(u64::from(*b)))
}
fn exercise(entry: &exact_game_core::ResourceEntry, kind: u64, bytes: Vec<u8>,
            project: impl Fn(&dyn std::any::Any) -> u64) {
    let mut cases: Vec<Vec<u8>> = (0..=bytes.len()).map(|n| bytes[..n].to_vec()).collect();
    cases.push([bytes.as_slice(), &[91,0,0]].concat());
    cases.push(vec![0,0,0,0]);
    cases.push(vec![255,255,255,255,0]);
    for data in cases {
        let mut src=vec![53,101];
        src.extend_from_slice(&data);
        for word in [kind, entry.id, src.len() as u64] { eprintln!("{word}"); }
        for b in &src { eprintln!("{b}"); }
        let mut r = Reader::new(&src);
        r.take(2).unwrap();
        let mut row = [0u64; 9];
        row[0] = entry.id;
        match (entry.decode)(&mut r) {
            Ok(root) => {
                let mut w = Writer::new();
                root.encode(&mut w);
                row[4] = project(root.as_any());
                row[5] = w.as_bytes().len() as u64;
                row[6] = hash(w.as_bytes());
                let copy = root.clone_rc();
                row[7] = u64::from(!std::rc::Rc::ptr_eq(&root, &copy));
                row[8] = project(copy.as_any());
            }
            Err(DecodeError::End{at}) => {row[1]=1;row[2]=at as u64;}
            Err(DecodeError::Invalid{at,what}) => {
                assert_eq!(what, "a count within the bytes");
                row[1]=2;row[2]=at as u64;
            }
            Err(e) => panic!("{e:?}"),
        }
        row[3] = r.position() as u64;
        for word in row { println!("{word}"); }
    }
}
fn main() {
    table::exercise();
    supplied::exercise();
}
