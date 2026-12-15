use crate::{cp::Checkpoint, reload::*, vector};
use exact_collection_api::{Collection, Demand, Refusal};
use std::cell::Cell;
type Presented = u8;
struct Port {
    uncertain: Cell<bool>,
    requested: Cell<bool>,
    view: Vec<u8>,
}
impl Port {
    fn read_at_head(&self, _: &Demand, _: u64) -> Result<&Self, Refusal> {
        self.requested.set(true);
        Ok(self)
    }
    fn rows(&self) -> std::slice::Iter<'_, u8> {
        self.view.iter()
    }
}
struct Admitted {
    collection: &'static Collection<'static>,
}
struct Owner {
    engine: Port,
    admitted: Admitted,
    reclaim_owed: bool,
}
impl Owner {
    fn resume(&self) -> Result<(u64, ()), Refusal> {
        self.check_authority()?;
        Ok((1, ()))
    }
    /*authority*/
    /*read*/
    fn publish(&mut self, staged: Staged, success: bool) -> Result<(), Refusal> {
        if !success {
            return Err(Refusal::Full);
        }
        /*publish*/
    }
}
struct Staged {
    retires: bool,
}
fn agrees(receipt: Option<Vec<u8>>, next: Checkpoint) -> bool { /*receipt*/
}
pub fn cases() {
    let c = &schema(Order::Served).collections[0];
    for bits in 0..32u8 {
        let mut p = Owner {
            engine: Port {
                uncertain: Cell::new(bits & 1 != 0),
                requested: Cell::new(false),
                view: vec![1, 2, 3],
            },
            admitted: Admitted { collection: c },
            reclaim_owed: bits & 4 != 0,
        };
        let mut d = demand(3);
        if bits & 2 != 0 {
            d.collection ^= 1
        }
        let next = Checkpoint::new(2, 1, bits & 8 != 0, [0; 32]);
        let mut receipt = next.receipt();
        if bits & 2 != 0 {
            receipt[3] = 1
        }
        if bits & 4 != 0 {
            receipt[32] ^= 1
        }
        let response = (bits & 1 == 0).then_some(receipt);
        let expected = agrees(response, next);
        let _ = p.publish(
            Staged {
                retires: bits & 8 != 0,
            },
            bits & 16 != 0,
        );
        for limit in [0, 1, 3, 4] {
            p.engine.requested.set(false);
            let (code, n) = match p.read(d.clone(), limit) {
                Err(Refusal::WrongCollection) => (8, 0),
                Err(Refusal::LostAuthority) => (13, 0),
                Ok((_, rows)) => (
                    if p.engine.requested.get() { 2 } else { 1 },
                    rows.len() as u8,
                ),
                _ => unreachable!(),
            };
            vector(
                "page_session",
                &[&[
                    bits,
                    limit as u8,
                    code,
                    n,
                    p.reclaim_owed as u8,
                    expected as u8,
                ]],
            )
        }
    }
}
