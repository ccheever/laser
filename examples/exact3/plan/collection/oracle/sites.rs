// Exercise the feature implementation at the pinned path, including
// the private work counters visible to the parent collection module.
extern crate alloc;
use exact_plan::{collection::{Operation, WriteSite}, ActionsId, Code, SlotsId};
#[path = "write_sites.rs"]
mod write_sites;
use write_sites::WriteSites;

fn main() {
    let mut trace = Vec::new();
    for n in [0, 1, 2, 7, 23] {
        let rows: Vec<_> = (0..n).map(|i| WriteSite {
            action: ActionsId(i),
            statement_offset: i+7,
            operation: Operation::Put,
            argument: Code { offset: 2*i, len: 3 },
            result: Some(SlotsId(13)),
            pending: None,
        }).collect();
        let a = WriteSites::from(rows);
        let mut note = |s: &WriteSites| {
            trace.extend((s.len() as u32).to_le_bytes());
            trace.extend((s.visits() as u64).to_le_bytes());
            trace.extend((s.encodes() as u64).to_le_bytes());
        };
        note(&a);
        assert_eq!(a.is_empty(), n==0);
        let mut b = a.clone();
        note(&b);
        assert_eq!(a,b);
        note(&a);
        b.charge_encode();
        note(&a);
        if n>0 {
            b[0].result = None;
            assert_ne!(a,b);
        }
        note(&b);
        assert_eq!((&a).into_iter().count(), n as usize);
        note(&b);
        assert_eq!(b.into_iter().count(), n as usize);
        note(&a);
        let mut edited=a.clone();
        let row=WriteSite {
            action: ActionsId(n), statement_offset: 7, operation: Operation::Remove,
            argument: Code {offset:2*n,len:3}, result:None, pending:None
        };
        edited.push(row);
        note(&edited);
        assert_eq!(edited.last().unwrap().action.0, n);
        note(&a);
        edited.truncate(0);
        note(&edited);
        assert_eq!(a.len(), n as usize);
    }
    std::fs::write("sites.bin",trace).unwrap();
}
