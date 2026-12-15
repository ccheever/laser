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
