// Locks and weak references protect the synchronous K loan on the host.
use super::*;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

#[allow(unsafe_code, unused_imports, dead_code)]
mod k {
    include!(concat!(env!("GM_WORK"), "/abi/feedback.rs"));
}

#[cfg(test)]
pub(super) const LIMIT: usize = 4;
type Storage = [u64; 38];

struct Shared {
    begin: Instant,
    storage: Mutex<Storage>,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Storage> {
        self.storage.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn now(&self) -> u64 {
        self.begin.elapsed().as_nanos() as u64
    }

    fn drain(&self, book: &mut Storage, replies: &mut Vec<Reply>, closing: bool) {
        let mut row = [0; 4];
        while k::gm_feedback_collect(book, self.now(), closing, &mut row).unwrap() {
            let [id, generation, kind, at] = row;
            let value = match kind {
                0 => Presentation::Presented { at },
                1 => Presentation::PresentSkipped,
                2 => Presentation::NotReported,
                _ => unreachable!(),
            };
            replies.push(Reply {
                submission: SubmissionId(id),
                generation: generation as u32,
                body: ReplyBody::Presentation(value),
            });
        }
    }
}

pub(super) struct Ticket {
    shared: Arc<Shared>,
    key: u64,
}

impl Ticket {
    pub fn callback(&self) -> impl Fn(Option<f64>) + Send + Sync + 'static {
        let weak = Arc::downgrade(&self.shared);
        let key = self.key;
        move |seconds| {
            if let Some(shared) = weak.upgrade() {
                k::gm_feedback_callback(
                    &mut *shared.lock(),
                    key,
                    seconds.is_some(),
                    seconds.map_or(0, f64::to_bits),
                )
                .unwrap();
            }
        }
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        k::gm_feedback_cancel(&mut *self.shared.lock(), self.key).unwrap();
    }
}

#[derive(Default)]
pub(super) struct Feedback(Option<Arc<Shared>>);

impl Feedback {
    pub fn ticket(&mut self) -> Ticket {
        let shared = self
            .0
            .get_or_insert_with(|| {
                Arc::new(Shared {
                    begin: Instant::now(),
                    storage: Mutex::new([0; 38]),
                })
            })
            .clone();
        let key = k::gm_feedback_ticket(&mut *shared.lock(), shared.now()).unwrap();
        assert_ne!(key, u64::MAX, "presentation sequence exhausted");
        Ticket { shared, key }
    }

    pub fn commit(
        &mut self,
        id: SubmissionId,
        generation: u32,
        ticket: Ticket,
        replies: &mut Vec<Reply>,
    ) {
        let mut book = ticket.shared.lock();
        assert!(
            k::gm_feedback_commit(&mut *book, ticket.key, id.0, generation).unwrap(),
            "encoding slot"
        );
        ticket.shared.drain(&mut book, replies, false);
    }

    pub fn collect(&mut self, replies: &mut Vec<Reply>, closing: bool) {
        if let Some(shared) = &self.0 {
            shared.drain(&mut shared.lock(), replies, closing);
        }
    }

    pub fn evicted(&self) -> u64 {
        self.0
            .as_ref()
            .map_or(0, |s| k::gm_feedback_evicted(&*s.lock()).unwrap())
    }

    pub fn has_pending(&self) -> bool {
        self.0
            .as_ref()
            .is_some_and(|s| k::gm_feedback_pending(&*s.lock()).unwrap())
    }

    pub fn has_pending_submission(&self, id: SubmissionId) -> bool {
        self.0
            .as_ref()
            .is_some_and(|s| k::gm_feedback_contains(&*s.lock(), id.0).unwrap())
    }

    #[cfg(test)]
    pub fn capacity(&self) -> usize {
        k::gm_feedback_capacity().unwrap() as usize
    }
}
