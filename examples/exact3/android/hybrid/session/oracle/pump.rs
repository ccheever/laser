// Run the original generic loop with scripted provider replies. Record
// every call, including any final fence/pump without a carrier drive.
use std::cell::RefCell;

struct Engine(RefCell<Vec<u8>>);
impl Engine {
    fn sync_auth_fence(&self) {
        self.0.borrow_mut().push(1);
    }
}
struct Loader;
impl Loader {
    fn pump(&self, engine: &Engine, _: &mut (), now: u64) {
        assert_eq!(now, u64::MAX);
        engine.0.borrow_mut().push(2);
    }
}
struct Carrier(u32, u32);
mod exact_core_engine {
    pub mod ibex_carrier {
        use super::super::*;
        pub(crate) fn drive_ibex_calls_with_fence(e: &Engine, c: &mut Carrier) -> (Vec<()>, bool) {
            e.0.borrow_mut().push(3);
            let reply = (vec![(); (c.0 & 1) as usize], c.1 & 1 != 0);
            c.0 >>= 1;
            c.1 >>= 1;
            reply
        }
    }
}
fn main() {
    for live in [false, true] {
        for rounds in 0..=16 {
            let mask = (1 << rounds) - 1;
            for (calls, fences) in [
                (mask, 0),
                (0, mask),
                (mask, mask),
                (mask & 0x5555, mask & 0xaaaa),
            ] {
                let mut e = Engine(RefCell::new(Vec::new()));
                let mut ibex = live.then_some(Carrier(calls, fences));
                stock(&mut e, &mut Loader, &mut (), &mut ibex, u64::MAX);
                let mut x = vec![if live { 6 } else { 2 }];
                x.extend(calls.to_le_bytes());
                x.extend(fences.to_le_bytes());
                emit(30, &x, &e.0.into_inner());
            }
            if !live {
                break;
            }
        }
    }
}
