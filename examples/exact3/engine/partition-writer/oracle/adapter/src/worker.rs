use crate::ffi;
use crate::{Answer, OriginLinks, Partition, PostRefused, Posted, Refused, Step, Writer};
use exact_collection_api::Descriptor;
use exact_collection_door::{CollectionKind, CollectionOp};
use exact_store_api::{Epoch, Refusal, StoreDirectory};
use std::marker::PhantomData;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

pub struct Start<F> {
    pub directory: F,
    pub path: PathBuf,
    pub schema: Descriptor<'static>,
    pub origin_links: OriginLinks,
    pub app_id: String,
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotKind {
    Open,
    Edit,
    Read,
    Install,
    Dismiss,
    Request,
}

const SLOT_COUNT: usize = SlotKind::Request as usize + 1;

impl SlotKind {
    pub fn collection(op: &CollectionOp) -> Result<Self, Refused> {
        crate::admit(op, false)
    }
}

impl From<CollectionKind> for SlotKind {
    fn from(kind: CollectionKind) -> Self {
        match ffi::pw_kind(kind as u32).unwrap() {
            0 => Self::Open,
            1 => Self::Edit,
            2 => Self::Read,
            _ => unreachable!(),
        }
    }
}

pub trait ServedWork: Send + 'static {
    type Answer: Send + 'static;
    type LaunchError: Send + 'static;

    fn kind(&self) -> Result<SlotKind, Refused>;

    fn replace_read(self) -> Self::Answer;

    fn answered(answer: &Self::Answer) -> SlotKind;
}

#[derive(Debug)]
pub enum ServedReport<A, E> {
    Launched(Result<Epoch, E>),
    Answered(A),
}

#[derive(Debug)]
pub enum Report<C> {
    Launched(Result<Epoch, Refused>),
    Answered(Answer<C>),
}

#[derive(Debug, PartialEq)]
pub enum Served<A> {
    Answered(A),
    Ran,
    Owed,
    Waiting,
    Idle,
}

pub trait Serve {
    type Work: ServedWork;

    fn epoch(&self) -> Epoch;
    const OPEN_FIRST: bool = false;
    fn accepts(&self, kind: SlotKind) -> bool;
    fn post(&mut self, work: Self::Work) -> Option<<Self::Work as ServedWork>::Answer>;
    fn step(&mut self) -> Served<<Self::Work as ServedWork>::Answer>;
    fn unanswered(&self) -> usize;
    fn close(self) -> Result<(), Refused>;
}

pub struct Run<'a, W: ServedWork, F, N> {
    inbox: &'a Inbox<W>,
    callbacks: &'a (F, N),
}

impl<W: ServedWork, F, N> Run<'_, W, F, N>
where
    F: Fn(Message<W>) -> Result<(), Message<W>>,
    N: Fn(),
{
    pub fn serve(self, launched: Result<impl Serve<Work = W>, W::LaunchError>) {
        self.inbox.run(launched, self.callbacks);
    }
}

pub struct Worker<C, W = Posted<C>> {
    inbox: Arc<Inbox<W>>,
    thread: Option<JoinHandle<()>>,
    poster: Box<Poster<W>>,
    pub(crate) admit: fn(&W) -> Result<SlotKind, Refused>,
    marker: PhantomData<fn(C)>,
}

struct Inbox<W> {
    state: Mutex<Slots<W>>,
    changed: Condvar,
    wake: AtomicU8,
}

const READY: u8 = 0;
const UNPUMPED: u8 = 1;
const SUPPRESSED: u8 = 2;

type Message<W> = ServedReport<<W as ServedWork>::Answer, <W as ServedWork>::LaunchError>;
type CloseCallback = Box<dyn FnOnce(Result<usize, Refused>) + Send>;

fn isolate_callback(callback: impl FnOnce()) {
    if let Err(payload) = catch_unwind(AssertUnwindSafe(callback)) {
        if let Err(during_drop) = catch_unwind(AssertUnwindSafe(|| drop(payload))) {
            std::mem::forget(during_drop);
        }
    }
}

type Poster<W> = dyn Fn(&Inbox<W>, MutexGuard<'_, Slots<W>>, W) + Send + Sync;

enum Slot<W> {
    Free,
    Posted(W),
    Taken,
}

struct Slots<W> {
    slots: [Slot<W>; SLOT_COUNT],
    queue: [u32; 19],
    #[cfg(test)]
    admitting: bool,
    #[cfg(test)]
    stop: bool,
    notification: Option<CloseCallback>,
    answer: Option<Result<usize, Refused>>,
    close_observers: Option<Box<Vec<CloseCallback>>>,
    #[cfg(test)]
    close_waiters: usize,
    #[cfg(test)]
    seed: crate::tests::Seed,
    #[cfg(test)]
    parks: Vec<usize>,
    #[cfg(test)]
    answers: usize,
    #[cfg(test)]
    rests: usize,
}

impl<W> Slots<W> {
    fn occupied(&self) -> bool {
        self.next(false).is_some()
    }
    fn next(&self, first: bool) -> Option<SlotKind> {
        Self::decode(ffi::pw_next(&self.queue, first).unwrap())
    }
    fn decode(index: u32) -> Option<SlotKind> {
        match index {
            0 => Some(SlotKind::Open),
            1 => Some(SlotKind::Edit),
            2 => Some(SlotKind::Read),
            3 => Some(SlotKind::Install),
            4 => Some(SlotKind::Dismiss),
            5 => Some(SlotKind::Request),
            6 => None,
            _ => unreachable!(),
        }
    }
    fn place(&mut self, kind: SlotKind, work: W) -> Slot<W> {
        self.replace_slot(kind, Slot::Posted(work))
    }
    fn replace_slot(&mut self, kind: SlotKind, slot: Slot<W>) -> Slot<W> {
        let value = match slot {
            Slot::Free => 0,
            Slot::Posted(_) => 1,
            Slot::Taken => 2,
        };
        ffi::pw_slot(&mut self.queue, kind as u32, value).unwrap();
        std::mem::replace(&mut self.slots[kind as usize], slot)
    }
    fn cancel(&mut self, event: u32) -> u32 {
        let action = ffi::pw_cancel(&mut self.queue, event).unwrap();
        #[cfg(test)]
        {
            self.stop = ffi::pw_stopping(&self.queue).unwrap();
            self.admitting = false;
        }
        action
    }
    fn drain(&mut self) -> [Slot<W>; SLOT_COUNT] {
        std::mem::replace(&mut self.slots, std::array::from_fn(|_| Slot::Free))
    }
    fn admitting(&self) -> bool {
        #[cfg(test)]
        if self.admitting {
            return true;
        }
        self.queue[12] != 0
    }
    fn stopped(&self) -> bool {
        ffi::pw_stopping(&self.queue).unwrap()
    }
    fn ended(&self) -> bool {
        ffi::pw_ended(&self.queue).unwrap()
    }
}

#[derive(Clone, Copy)]
enum Wait {
    No,
    Post,
    Rest,
}

impl<C: Send + 'static> Worker<C> {
    pub fn start<D, F>(
        launch: Start<F>,
        reply: impl Fn(Report<C>) + Send + Sync + 'static,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, Refused>
    where
        D: StoreDirectory,
        F: FnOnce() -> D + Send + 'static,
    {
        Self::start_reporting(
            launch,
            move |report| {
                reply(report);
                Ok(())
            },
            wake,
        )
    }

    pub fn start_reporting<D, F>(
        launch: Start<F>,
        reply: impl Fn(Report<C>) -> Result<(), Report<C>> + Send + Sync + 'static,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, Refused>
    where
        D: StoreDirectory,
        F: FnOnce() -> D + Send + 'static,
    {
        let Start {
            directory,
            path,
            schema,
            origin_links,
            app_id,
            name,
        } = launch;
        Self::start_serving(
            path,
            move |path, run| {
                let partition = Partition {
                    schema: &schema,
                    app_id: &app_id,
                    name: &name,
                    origin_links,
                };
                run.serve(Writer::launch(directory(), path, partition));
            },
            reporting(reply),
            wake,
        )
    }
}

pub(crate) fn reporting<C: Send + 'static>(
    reply: impl Fn(Report<C>) -> Result<(), Report<C>> + Send + Sync + 'static,
) -> impl Fn(Message<Posted<C>>) -> Result<(), Message<Posted<C>>> + Send + Sync + 'static {
    move |report| {
        reply(match report {
            ServedReport::Launched(outcome) => Report::Launched(outcome),
            ServedReport::Answered(answer) => Report::Answered(answer),
        })
        .map_err(|report| match report {
            Report::Launched(outcome) => ServedReport::Launched(outcome),
            Report::Answered(answer) => ServedReport::Answered(answer),
        })
    }
}

impl<C, W: ServedWork> Worker<C, W> {
    pub fn start_serving<F, N>(
        path: PathBuf,
        launch: impl FnOnce(&Path, Run<'_, W, F, N>) + Send + 'static,
        reply: F,
        wake: N,
    ) -> Result<Self, Refused>
    where
        F: Fn(Message<W>) -> Result<(), Message<W>> + Send + Sync + 'static,
        N: Fn() + Send + Sync + 'static,
    {
        if !ffi::pw_start(
            path.as_os_str()
                .as_encoded_bytes()
                .first()
                .copied()
                .unwrap_or(0) as u32,
        )
        .unwrap()
        {
            let why = format!("{} is not absolute", path.display());
            return Err(Refused::Store(Refusal::HostFailure(why)));
        }
        let inbox = Arc::new(Inbox {
            state: Mutex::new(Slots {
                slots: std::array::from_fn(|_| Slot::Free),
                queue: [0; 19],
                #[cfg(test)]
                admitting: false,
                #[cfg(test)]
                stop: false,
                notification: None,
                answer: None,
                close_observers: None,
                #[cfg(test)]
                close_waiters: 0,
                #[cfg(test)]
                seed: Default::default(),
                #[cfg(test)]
                parks: Vec::new(),
                #[cfg(test)]
                answers: 0,
                #[cfg(test)]
                rests: 0,
            }),
            changed: Condvar::new(),
            wake: AtomicU8::new(READY),
        });
        let callbacks = Arc::new((reply, wake));
        let shared = inbox.clone();
        let owner = callbacks.clone();
        let spawned = std::thread::Builder::new()
            .name("exact.partition".into())
            .spawn(move || {
                let _closing = Closing(&shared, &callbacks.1);
                launch(
                    &path,
                    Run {
                        inbox: &shared,
                        callbacks: &callbacks,
                    },
                );
            });
        let thread = spawned.map_err(|e| Refused::Store(Refusal::HostFailure(e.to_string())))?;
        Ok(Self {
            inbox,
            thread: Some(thread),
            poster: Box::new(move |inbox, state, read: W| {
                inbox.report(state, ServedReport::Answered(read.replace_read()), &owner);
            }),
            admit: W::kind,
            marker: PhantomData,
        })
    }

    pub fn post(&self, work: W) -> Result<(), PostRefused<W>> {
        let mut state = self.inbox.lock();
        let why = match (self.admit)(&work) {
            Err(why) => why,
            Ok(kind) => {
                match ffi::pw_inbox(&state.queue, state.admitting(), kind as u32).unwrap() {
                    3 => Refused::Ended,
                    0 => {
                        state.place(kind, work);
                        self.inbox.changed.notify_all();
                        return Ok(());
                    }
                    1 => {
                        if let Slot::Posted(replaced) = state.place(kind, work) {
                            (self.poster)(&self.inbox, state, replaced);
                        }
                        self.inbox.changed.notify_all();
                        return Ok(());
                    }
                    2 => return Ok(()),
                    _ => Refused::Full,
                }
            }
        };
        Err(PostRefused { why, work })
    }
}

impl<C, W> Worker<C, W> {
    pub fn pumped(&self) {
        let _ = self.inbox.wake.compare_exchange(
            UNPUMPED,
            ffi::pw_wake(UNPUMPED as u32, true, false).unwrap() as u8,
            Ordering::Release,
            Ordering::Relaxed,
        );
    }

    pub fn worker_ended(&self) -> bool {
        self.inbox.lock().ended()
    }

    pub fn close(&self) -> Result<usize, Refused> {
        let mut state = self.inbox.lock();
        let action = state.cancel(1);
        if action == 0 {
            return Err(Refused::Ended);
        }
        if action == 2 {
            drop(self.inbox.wait_ended(state));
            return Err(Refused::Ended);
        }
        let slots = state.drain();
        #[cfg(test)]
        if state.seed == crate::tests::Seed::Uncounted {
            state.queue[17] = 0;
        }
        drop(state);
        drop(slots);

        self.inbox.changed.notify_all();
        let mut state = self.inbox.wait_ended(self.inbox.lock());
        match state.answer.take() {
            Some(result) => result.map(|held| discarded(&state.queue, held)),
            _ => Err(Refused::Ended),
        }
    }

    pub fn begin_close(&self, on_closed: impl FnOnce(Result<usize, Refused>) + Send + 'static) {
        let mut state = self.inbox.lock();
        let action = state.cancel(2);
        if action == 0 {
            drop(state);
            isolate_callback(|| on_closed(Err(Refused::Ended)));
            return;
        }
        if action == 1 {
            let observers = state.close_observers.get_or_insert_with(Default::default);
            observers.push(Box::new(on_closed));
            return;
        }
        let slots = state.drain();
        state.notification = Some(Box::new(on_closed));
        self.inbox.wake.store(SUPPRESSED, Ordering::Release);
        drop(state);
        self.inbox.changed.notify_all();
        drop(slots);
    }

    pub fn close_and_detach(mut self) {
        self.detach_on_drop();
    }

    pub fn detach_on_drop(&mut self) {
        drop(self.thread.take());
    }
}

impl<C, W> Drop for Worker<C, W> {
    fn drop(&mut self) {
        let mut state = self.inbox.lock();
        state.cancel(if self.thread.is_none() { 3 } else { 4 });
        let waiting = state.drain();
        #[cfg(test)]
        let detach = state.seed == crate::tests::Seed::Detach;
        drop(state);
        drop(waiting);
        self.inbox.changed.notify_all();
        #[cfg(test)]
        if detach {
            return;
        }
        if let Some(thread) = self.thread.take() {
            if ffi::pw_join(false, thread.thread().id() == std::thread::current().id()).unwrap() {
                let _ = thread.join();
            }
        }
    }
}

fn discarded(queue: &[u32], held: usize) -> usize {
    let count = ffi::pw_discarded(queue, held as u64).unwrap() as usize;
    if count < held {
        // An external Serve can report usize::MAX. Preserve this build's
        // overflow-checks setting on the carry path only.
        return held + queue[17] as usize;
    }
    count
}

struct Closing<'a, W, N: Fn()>(&'a Inbox<W>, &'a N);

impl<W, N: Fn()> Drop for Closing<'_, W, N> {
    fn drop(&mut self) {
        let mut state = self.0.lock();
        #[cfg(test)]
        if state.seed == crate::tests::Seed::Unguarded {
            state.queue[14] = 1;
            self.0.changed.notify_all();
            return;
        }
        let action = ffi::pw_terminate(&mut state.queue).unwrap();
        self.0.changed.notify_all();
        let queue = state.queue;
        let result = if action == 1 {
            state.answer.take().unwrap_or(Err(Refused::Ended))
        } else {
            Err(Refused::Ended)
        };
        let notification = state.notification.take();
        let count = ffi::pw_observers(&mut state.queue).unwrap();
        let observers = state.close_observers.take();
        drop(state);
        if action == 1 {
            let callback = notification.unwrap();
            isolate_callback(|| callback(result.map(|held| discarded(&queue, held))));
        } else if action == 2 {
            isolate_callback(|| self.0.notify(self.1, false));
        }
        if let Some(observers) = observers {
            assert_eq!(observers.len(), count as usize);
            for observer in *observers {
                isolate_callback(|| observer(Err(Refused::Ended)));
            }
        }
    }
}

impl<W> Inbox<W> {
    fn lock(&self) -> MutexGuard<'_, Slots<W>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait_ended<'a>(&self, state: MutexGuard<'a, Slots<W>>) -> MutexGuard<'a, Slots<W>> {
        #[cfg(test)]
        let state = {
            let mut state = state;
            state.close_waiters += 1;
            self.changed.notify_all();
            state
        };
        let state = self
            .changed
            .wait_while(state, |state| !state.ended())
            .unwrap_or_else(PoisonError::into_inner);
        #[cfg(test)]
        let state = {
            let mut state = state;
            state.close_waiters -= 1;
            state
        };
        state
    }

    fn notify(&self, wake: &impl Fn(), rejected: bool) {
        let next = ffi::pw_wake(READY as u32, false, rejected).unwrap() as u8;
        if next == SUPPRESSED {
            return;
        }
        if self
            .wake
            .compare_exchange(READY, next, Ordering::AcqRel, Ordering::Relaxed)
            .is_ok()
        {
            wake();
        }
    }
}

impl<W: ServedWork> Inbox<W> {
    fn report(
        &self,
        mut state: MutexGuard<'_, Slots<W>>,
        report: Message<W>,
        (reply, wake): &(impl Fn(Message<W>) -> Result<(), Message<W>>, impl Fn()),
    ) {
        #[cfg(test)]
        {
            state.answers += usize::from(matches!(report, ServedReport::Answered(_)));
        }
        #[cfg(not(test))]
        let _ = &mut state;
        let rejected = reply(report).err();
        self.notify(wake, rejected.is_some());
        drop(state);
        drop(rejected);
    }

    fn run(
        &self,
        launched: Result<impl Serve<Work = W>, W::LaunchError>,
        callbacks: &(impl Fn(Message<W>) -> Result<(), Message<W>>, impl Fn()),
    ) {
        let mut state = self.lock();
        let mut writer = match launched {
            Ok(writer) => writer,
            Err(why) => return self.report(state, ServedReport::Launched(Err(why)), callbacks),
        };
        ffi::pw_online(&mut state.queue).unwrap();
        self.report(state, ServedReport::Launched(Ok(writer.epoch())), callbacks);
        let (mut wait, mut debt) = (Wait::No, [0u32]);
        while self.take(wait, &mut writer, callbacks) {
            let step = match writer.step() {
                Served::Answered(answer) => {
                    self.answered(answer, callbacks);
                    0
                }
                Served::Ran => 1,
                Served::Owed => 2,
                Served::Waiting => 3,
                Served::Idle => 4,
            };
            wait = match ffi::pw_wait(&mut debt, step).unwrap() {
                0 => Wait::No,
                1 => Wait::Post,
                2 => Wait::Rest,
                _ => unreachable!(),
            };
            #[cfg(test)]
            if step == 2 || step == 3 {
                match self.lock().seed {
                    crate::tests::Seed::BlockOwed => wait = Wait::Post,
                    crate::tests::Seed::Restless if step == 2 => wait = Wait::No,
                    _ => {}
                }
            }
        }
        if ffi::pw_closing(&self.lock().queue).unwrap() != 0 {
            let held = writer.unanswered();
            #[cfg(test)]
            let skip = self.lock().seed == crate::tests::Seed::NoClose;
            #[cfg(not(test))]
            let skip = false;
            let result = if skip {
                Ok(held)
            } else {
                writer.close().map(|()| held)
            };
            let mut state = self.lock();
            state.answer = Some(result);
        }
    }

    fn take<S: Serve<Work = W>>(
        &self,
        wait: Wait,
        writer: &mut S,
        callbacks: &(impl Fn(Message<W>) -> Result<(), Message<W>>, impl Fn()),
    ) -> bool {
        let first = S::OPEN_FIRST;
        let mut state = self.lock();
        let idle =
            |s: &mut Slots<W>| ffi::pw_park(s.stopped(), s.occupied(), false, false).unwrap();
        state = match wait {
            Wait::No => state,
            Wait::Post => {
                #[cfg(test)]
                {
                    let answers = state.answers;
                    state.parks.push(answers);
                    self.changed.notify_all();
                }
                self.changed
                    .wait_while(state, idle)
                    .unwrap_or_else(PoisonError::into_inner)
            }
            Wait::Rest => {
                #[cfg(test)]
                {
                    state.rests += 1;
                }
                let resting = |s: &mut Slots<W>| {
                    let slot = s.next(first);
                    let accepts = !s.stopped() && slot.is_some_and(|k| writer.accepts(k));
                    ffi::pw_park(s.stopped(), slot.is_some(), accepts, true).unwrap()
                };
                self.changed
                    .wait_timeout_while(
                        state,
                        Duration::from_millis(ffi::pw_rest().unwrap()),
                        resting,
                    )
                    .unwrap_or_else(PoisonError::into_inner)
                    .0
            }
        };
        let action = ffi::pw_run(&state.queue, first).unwrap();
        if action == 7 {
            return false;
        }
        let mut replaced = None;
        let mut next = Slots::<W>::decode(action);
        while let Some(kind) = next {
            if ffi::pw_handoff(state.stopped(), true, writer.accepts(kind)).unwrap() != 2 {
                break;
            }
            let taken = if ffi::pw_release(kind as u32, true).unwrap() == 0 {
                Slot::Free
            } else {
                Slot::Taken
            };
            let Slot::Posted(work) = state.replace_slot(kind, taken) else {
                unreachable!("only posted slots are taken");
            };
            if let Some(answer) = writer.post(work) {
                debug_assert!(replaced.is_none(), "only one read can be replaced per take");
                replaced = Some(answer);
            }
            next = state.next(first);
        }
        if let Some(answer) = replaced {
            self.report(state, ServedReport::Answered(answer), callbacks);
        }
        true
    }

    fn answered(
        &self,
        answer: W::Answer,
        callbacks: &(impl Fn(Message<W>) -> Result<(), Message<W>>, impl Fn()),
    ) {
        let mut state = self.lock();
        let kind = W::answered(&answer);
        if ffi::pw_release(kind as u32, false).unwrap() == 0 {
            state.replace_slot(kind, Slot::Free);
        }
        self.report(state, ServedReport::Answered(answer), callbacks);
    }
}

impl<C: Send + 'static> ServedWork for Posted<C> {
    type Answer = Answer<C>;
    type LaunchError = Refused;

    fn kind(&self) -> Result<SlotKind, Refused> {
        let Posted::Origin(work) = self;
        SlotKind::collection(&work.op)
    }

    fn replace_read(self) -> Self::Answer {
        let Posted::Origin(work) = self;
        crate::retired(work)
    }

    fn answered(answer: &Self::Answer) -> SlotKind {
        let Answer::Origin { reply, .. } = answer;
        reply.kind().into()
    }
}

impl<D: StoreDirectory, C: Send + 'static> Serve for Writer<'_, D, C> {
    type Work = Posted<C>;

    const OPEN_FIRST: bool = true;

    fn epoch(&self) -> Epoch {
        self.epoch()
    }

    fn accepts(&self, _kind: SlotKind) -> bool {
        true
    }

    fn post(&mut self, work: Self::Work) -> Option<Answer<C>> {
        match self.post(work) {
            Ok(replaced) => replaced,
            Err(_) => panic!("the writer's slot of this kind is free"),
        }
    }

    fn step(&mut self) -> Served<Answer<C>> {
        match self.settled_step() {
            Step::Answered(answer) => Served::Answered(answer),
            Step::Ran => Served::Ran,
            Step::Owed => Served::Owed,
            Step::Waiting => Served::Waiting,
            Step::Idle => Served::Idle,
        }
    }

    fn unanswered(&self) -> usize {
        self.unanswered()
    }

    fn close(self) -> Result<(), Refused> {
        self.close()
    }
}

#[cfg(test)]
#[path = "worker_probe_tests.rs"]
mod probe;
