// Mutex guards and native payloads cannot cross the portable ABI. Slot
// order and wake sequencing are chosen by the K mailbox under the guard.
use super::{held, Mail};
use crate::k;
use std::sync::Mutex;

#[derive(Default)]
struct Queue {
    cursor: [u64; 2],
    slots: Vec<Option<Mail>>,
}
#[derive(Default)]
pub(crate) struct Mailbox {
    mail: Mutex<Queue>,
    wake: Mutex<Option<Box<dyn Fn() + Send>>>,
}
impl Mailbox {
    pub(crate) fn take(&self) -> Vec<Mail> {
        let mut queue = held(&self.mail);
        let mut messages = Vec::new();
        let capacity = queue.slots.len() as u64;
        loop {
            let slot = k::lx_mail_slot(&mut queue.cursor, false, capacity).unwrap();
            if slot == 0 {
                break;
            }
            messages.push(queue.slots[slot as usize - 1].take().unwrap());
        }
        queue.slots.clear();
        messages
    }
    pub(crate) fn wake_with(&self, wake: Box<dyn Fn() + Send>) {
        *held(&self.wake) = Some(wake);
    }
    pub(super) fn put(&self, mail: Mail) {
        let mut phase = 0;
        let mut queue = None;
        let mut wake = None;
        let mut message = Some(mail);
        loop {
            phase = k::lx_notify(
                phase,
                wake.as_ref().is_some_and(
                    |f: &std::sync::MutexGuard<'_, Option<Box<dyn Fn() + Send>>>| f.is_some(),
                ),
            )
            .unwrap();
            match phase {
                0 => break,
                1 => queue = Some(held(&self.mail)),
                2 => {
                    let q = queue.as_mut().unwrap();
                    q.slots.push(None);
                    let capacity = q.slots.len() as u64;
                    let slot = k::lx_mail_slot(&mut q.cursor, true, capacity).unwrap();
                    assert_ne!(slot, 0);
                    q.slots[slot as usize - 1] = message.take();
                }
                3 => {
                    drop(queue.take());
                    wake = Some(held(&self.wake));
                }
                4 => wake.as_ref().unwrap().as_ref().unwrap()(),
                5 => drop(wake.take()),
                _ => unreachable!(),
            }
        }
    }
}

// Project native Value variants into a loan for the plan wire writer.
pub(super) fn encode(root: exact_plan::Value) -> Vec<u8> {
    use exact_plan::Value::*;
    let mut bytes = Vec::new();
    let mut parents = Vec::new();
    let mut cursors = Vec::new();
    let mut depth = 0usize;
    let mut current = &root;
    loop {
        let (kind, payload) = match current {
            Number(v) => (0, v.to_bits()),
            Bool(v) => (1, u64::from(*v)),
            HeapStr(_) => (2, 0),
            InlineStr(_) => (3, 0),
            Unit => (4, 0),
            Option(v) => (5, u64::from(v.is_some())),
            List(v) => (6, v.len() as u64),
            Record(v) => (7, v.len() as u64),
        };
        let text = current.as_str().unwrap_or_default().as_bytes();
        let info = k::lx_reply(kind, payload, text, &mut []).unwrap();
        assert_ne!(info, u64::MAX);
        let pos = bytes.len();
        bytes.resize(pos + info as u32 as usize, 0);
        assert_eq!(
            k::lx_reply(kind, payload, text, &mut bytes[pos..]).unwrap(),
            info
        );
        parents.truncate(depth);
        parents.push(current);
        cursors.resize(depth + 1, 0);
        let next =
            k::lx_reply_next(&mut cursors, depth.try_into().unwrap(), (info >> 32) as u32).unwrap();
        assert_ne!(next, u64::MAX);
        if next == 0 {
            return bytes;
        }
        depth = (next >> 32) as usize;
        current = match parents[depth - 1] {
            Option(Some(v)) => v.as_ref(),
            List(items) | Record(items) => &items[next as u32 as usize],
            _ => unreachable!(),
        };
    }
}
