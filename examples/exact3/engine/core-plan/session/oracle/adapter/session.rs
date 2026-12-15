// The Session still exposes the clock to Rust's unported graph. The
// corresponding Rust fields cache the K result after each publication.
use super::SlotId;
use alloc::rc::Rc;
use core::cell::RefCell;

#[allow(unused_imports, dead_code)]
pub(super) mod native {
    include!(concat!(env!("OUT_DIR"), "/session.rs"));
}

#[derive(Clone)]
pub(super) struct Port(Rc<RefCell<native::host::Session>>);

impl Port {
    pub(super) fn new() -> Self {
        let mut host = native::host::Session::new(1).unwrap();
        host.create(0).unwrap();
        Self(Rc::new(RefCell::new(host)))
    }
    pub(super) fn call(&self, op: u32, msg: &mut [u64; 10]) -> u32 {
        self.0.borrow_mut().send(0, op, &[], &[], msg).unwrap()
    }
    pub(super) fn launch(&self, now: f64, column: bool, needs: bool, selection: u32) -> bool {
        let mut msg = [0; 10];
        msg[..4].copy_from_slice(&[now.to_bits(), column as u64, needs as u64, selection as u64]);
        assert_eq!(self.call(0, &mut msg), 0);
        msg[1] != 0
    }
    pub(super) fn time(&self) -> f64 {
        let mut msg = [0; 10];
        assert_eq!(self.call(1, &mut msg), 0);
        f64::from_bits(msg[0])
    }
    pub(super) fn anchor(&self, op: u32, parent: SlotId, child: u32) -> Option<u32> {
        let mut msg = [0; 10];
        msg[0] = (parent.generation as u64) << 32 | parent.slot as u64;
        msg[1] = child as u64;
        assert_eq!(self.call(op, &mut msg), 0);
        (msg[0] != 0).then_some(msg[1] as u32)
    }
}

// The state cache provides Rust's borrowed &[String]. Only CpSession
// decides membership, order, duplicate handling and the close result.
impl Port {
    pub(super) fn modal(&self, id: &str, show: bool, cache: &mut Vec<String>) -> bool {
        let mut msg = [0; 10];
        let op = if show { 6 } else { 7 };
        let code = self
            .0
            .borrow_mut()
            .send(0, op, id.as_bytes(), &[], &mut msg)
            .unwrap();
        assert_eq!(code, 0);
        let found = msg[0] != 0;
        let mut rows = Vec::new();
        loop {
            let mut words = Vec::new();
            loop {
                msg = [0; 10];
                msg[0] = rows.len() as u64;
                msg[1] = words.len() as u64;
                assert_eq!(self.call(8, &mut msg), 0);
                let width = msg[1] as usize;
                if width == 0 {
                    assert_eq!(rows.len() as u64, msg[0]);
                    *cache = rows;
                    return found;
                }
                let take = (width - words.len()).min(8);
                words.extend_from_slice(&msg[2..2 + take]);
                if words.len() == width {
                    break;
                }
            }
            let size = (words[0] >> 32) as usize;
            let mut bytes: Vec<u8> = words[1..].iter().flat_map(|w| w.to_le_bytes()).collect();
            bytes.truncate(size);
            rows.push(String::from_utf8(bytes).unwrap());
        }
    }
}
