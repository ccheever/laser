//! The one writer of a partition's directory (LLP 1172.026.006 §9, patch 4).
//!
//! A writer holds the partition's one writable store handle and runs one unit at a time:
//! [`Writer::post`] takes work into one slot of its kind (open, edit, read) and
//! [`Writer::step`] runs one edit attempt, one read, one open or one maintenance slice, and returns, with the capability and reply of the work it
//! answered, if any, for the host to deliver. It has no thread, channel or clock; [`Worker`]
//! runs it on its own thread.
//!
//! A launch is a new writer: the store gives it the next epoch and its handle under
//! one exclusive lease, after checking admission. A reopen
//! inside one launch, after a host failure fenced the handle, drops the old
//! handle first, opens at the same epoch and opens the origin again if it was open; on a
//! store that holds the origin neither writes anything.
#![deny(unsafe_code)]
#[allow(unsafe_code, unused_imports)]
mod bindings {
    include!(concat!(env!("PW_BUILD"), "/abi/observed.rs"));
}
use bindings::ffi;

use exact_collection::{Engine, PreparedOpen};
pub use exact_collection::{OriginLinks, ProjectedOrigin};
use exact_collection_api::origin::{StoreWhy, check_catalog};
use exact_collection_api::{CollectionId, Descriptor, SourceId};
use exact_collection_door::{
    CollectionOp, CollectionReply, CollectionWork, EditDelivery, EditReply, OriginPort,
    OriginRefusal, ReplaceRefusal,
};
use exact_store_api::{Epoch, OpenDecision, Refusal, StoreDirectory, StoreRead};
use std::fmt;
use std::path::{Path, PathBuf};

pub mod paged;
mod served;
mod worker;
pub use worker::{
    Report, Run, Serve, Served as ServedStep, ServedReport, ServedWork, SlotKind, Start, Worker,
};

/// Work posted to the partition's writer. An origin collection's is the only kind so far;
/// another kind is a new variant, so a host matches it with a wildcard arm.
///
/// ```compile_fail,E0004
/// fn post(work: exact_partition_writer::Posted<()>) {
///     match work {
///         exact_partition_writer::Posted::Origin(_) => {}
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Posted<C> {
    Origin(CollectionWork<C>),
}

/// The answer to one posted piece of work, for the host to deliver with its capability.
///
/// ```compile_fail,E0004
/// fn deliver(answer: exact_partition_writer::Answer<()>) {
///     match answer {
///         exact_partition_writer::Answer::Origin { .. } => {}
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Answer<C> {
    Origin {
        capability: C,
        reply: CollectionReply,
    },
}

/// The partition's collections: its catalog and the collection's full names. A catalog that
/// names a source serving the collection makes it a served partition: its writer opens the
/// store's source port, answers an open and a read from the source's head, and commits a
/// replace; it takes no edit.
#[derive(Clone, Copy)]
pub struct Partition<'a> {
    pub schema: &'a Descriptor<'a>,
    pub app_id: &'a str,
    pub name: &'a str,
    /// The durable entries selected for a projected origin order.
    pub origin_links: OriginLinks,
}

/// Why the writer refused to launch, reopen or take a post.
///
/// ```compile_fail,E0004
/// fn remedy(why: exact_partition_writer::Refused) {
///     use exact_partition_writer::Refused::*;
///     match why {
///         Store(_) | Partition(_) | Origin(_) | ReadLimit(_) | Full | Ended | MigrationRequired | SourceMigrationRequired(_) | NotServed => {}
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Refused {
    /// The store refused the open: busy, superseded, damaged, failed, or at its last epoch.
    Store(Refusal),
    /// The catalog does not select the origin by its names.
    Partition(OriginRefusal),
    /// The reopened handle refused the origin's open, which had succeeded before; or a
    /// fenced writer was closed, with no handle to close.
    Origin(OriginRefusal),
    /// A read asks for more rows than a presented run holds.
    ReadLimit(usize),
    /// Work of this kind is unanswered. Post the next after its answer.
    Full,
    /// The worker takes no work: its launch has not succeeded, or it stopped.
    Ended,
    MigrationRequired,
    SourceMigrationRequired(SourceId),
    NotServed,
}

pub const READ_LIMIT: usize = 256;

pub const SLICES: usize = 16;

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Store(why) => fmt::Display::fmt(why, f),
            Self::Partition(why) | Self::Origin(why) => fmt::Display::fmt(why, f),
            Self::ReadLimit(n) => f.write_str(&message(1, *n as u64)),
            Self::Full => f.write_str(&message(2, 0)),
            Self::Ended => f.write_str(&message(3, 0)),
            Self::MigrationRequired => f.write_str(&message(4, 0)),
            Self::SourceMigrationRequired(id) => f.write_str(&message(5, *id as u64)),
            Self::NotServed => f.write_str(&message(6, 0)),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Step<C> {
    Answered(Answer<C>),
    Ran,
    Owed,
    Waiting,
    Idle,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PostRefused<W> {
    pub why: Refused,
    pub work: W,
}

pub type NotPosted<C> = PostRefused<Posted<C>>;

pub struct Writer<'a, D: StoreDirectory, C> {
    directory: D,
    path: PathBuf,
    partition: Partition<'a>,
    engine: Option<Engine<'a, D::Handle>>,
    work: [Option<CollectionWork<C>>; 3],
    state: [u64; 24],
    served: Option<served::Part>,
    #[cfg(test)]
    pub(crate) served_lookups: usize,
    #[cfg(test)]
    seed: tests::Seed,
}

impl<'a, D: StoreDirectory, C> Writer<'a, D, C> {
    pub fn launch(directory: D, path: &Path, partition: Partition<'a>) -> Result<Self, Refused> {
        let (selection, _lookups) = select(partition, false)?;
        let path = absolute_path(path)?;
        let opened = open_next_checked(&directory, &path, |store| {
            match (
                ffi::pw_prepare(matches!(selection, Selection::Served(_)), false, false).unwrap(),
                selection,
            ) {
                (2, Selection::Served(_)) => {
                    let mut prepared =
                        PreparedOpen::flat(partition.schema, store).map_err(served::open_error)?;
                    let layout = prepared.take_layout();
                    let decision = match ffi::pw_layout(true, layout.is_some()).unwrap() {
                        1 => OpenDecision::Accept,
                        2 => OpenDecision::Commit(layout.unwrap()),
                        _ => unreachable!(),
                    };
                    Ok((Some(prepared), decision))
                }
                (0, Selection::Origin(id)) => {
                    let layout = store
                        .read(&exact_collection::layout::layout_key(id))
                        .map_err(Refused::Store)?;
                    if ffi::pw_prepare(false, false, layout.is_some_and(|bytes| !bytes.is_empty()))
                        .unwrap()
                        == 1
                    {
                        return Err(Refused::MigrationRequired);
                    }
                    Ok((None, OpenDecision::Accept))
                }
                _ => unreachable!(),
            }
        });
        let (handle, epoch, prepared) = match opened {
            Ok(opened) => opened,
            Err(why) => return Err(why),
        };
        let mut writer = Self {
            directory,
            path,
            partition,
            engine: None,
            work: [None, None, None],
            state: {
                let mut s = [0; 24];
                ffi::pw_launch(&mut s, epoch, matches!(selection, Selection::Served(_))).unwrap();
                s
            },
            served: match selection {
                Selection::Served(served) => Some(served::Part::new(served)),
                Selection::Origin(_) => None,
            },
            #[cfg(test)]
            served_lookups: _lookups.0,
            #[cfg(test)]
            seed: tests::Seed::None,
        };
        writer.engine = Some(writer.origin(handle, prepared)?);
        Ok(writer)
    }

    pub fn epoch(&self) -> Epoch {
        ffi::pw_writer_epoch(&self.state).unwrap()
    }

    pub fn fenced(&self) -> bool {
        ffi::pw_fenced(&self.state).unwrap()
    }

    pub fn reopen(&mut self) -> Result<(), Refused> {
        ffi::pw_reopen(&mut self.state, 0).unwrap();
        self.engine = None;
        let handle = match self.directory.open(&self.path, self.epoch()) {
            Ok(handle) => handle,
            Err(why) => return Err(Refused::Store(why)),
        };
        let mut engine = match self.origin(handle, None) {
            Ok(engine) => engine,
            Err(why) => return Err(why),
        };
        if ffi::pw_reopen(&mut self.state, 1).unwrap() == 2 {
            let Partition { app_id, name, .. } = self.partition;
            OriginPort::open(&mut engine, app_id, name).map_err(Refused::Origin)?;
        }
        ffi::pw_reopen(&mut self.state, 2).unwrap();
        self.engine = Some(engine);
        Ok(())
    }

    pub fn close(mut self) -> Result<(), Refused> {
        if !ffi::pw_close(&mut self.state).unwrap() {
            return Err(Refused::Origin(OriginRefusal::RecoveryRequired));
        };
        let directory = &self.directory;
        directory
            .close(self.engine.take().unwrap().into_store())
            .map_err(Refused::Store)
    }

    pub(crate) fn unanswered(&self) -> usize {
        ffi::pw_count(&self.state).unwrap() as usize
    }

    fn origin(
        &self,
        handle: D::Handle,
        prepared: Option<PreparedOpen<'a>>,
    ) -> Result<Engine<'a, D::Handle>, Refused> {
        let Partition {
            schema,
            app_id,
            name,
            origin_links,
        } = self.partition;
        match ffi::pw_is_served(&self.state).unwrap() {
            true => {
                let prepared = match prepared {
                    Some(prepared) => prepared,
                    None => PreparedOpen::flat(schema, &handle).map_err(served::open_error)?,
                };
                prepared.attach(handle).map_err(served::open_error)
            }
            false => Engine::new_origin_selected(schema, handle, app_id, name, origin_links)
                .map_err(Refused::Partition),
        }
    }

    pub fn post(&mut self, work: Posted<C>) -> Result<Option<Answer<C>>, NotPosted<C>> {
        let Posted::Origin(work) = work;
        let tag = work.op.kind() as u32;
        let limit = match &work.op {
            CollectionOp::Read { limit, .. } => *limit,
            _ => 0,
        };
        #[cfg(test)]
        let before = self.state;
        #[cfg_attr(not(test), allow(unused_mut))]
        let mut rc = ffi::pw_post(&mut self.state, tag, limit as u64).unwrap();
        #[cfg(test)]
        {
            if rc == 6 && self.seed.admissible(Err(Refused::ReadLimit(limit))).is_ok() {
                rc = ffi::pw_post(&mut self.state, tag, 0).unwrap();
            }
            if self.seed == tests::Seed::AheadOfTheOpen && tag == 3 {
                self.state[7] = self.state[3];
            }
            if self.seed == tests::Seed::CountedBeforeFull && rc == 2 {
                self.state[15 + ffi::pw_kind(tag).unwrap() as usize] = 0;
            }
            if self
                .served
                .as_ref()
                .is_some_and(|p| p.seed == tests::Seed::SharedCount)
            {
                self.state[15] = before[15];
            }
        }
        let why = match rc {
            0 | 1 => {
                let slot = ffi::pw_kind(tag).unwrap() as usize;
                let old = self.work[slot].replace(work);
                return Ok(match rc {
                    1 => Some(retired(old.unwrap())),
                    _ => None,
                });
            }
            2 => Refused::Full,
            6 => Refused::ReadLimit(limit),
            7 => Refused::MigrationRequired,
            _ => unreachable!(),
        };
        Err(NotPosted {
            why,
            work: Posted::Origin(work),
        })
    }
    fn sync_engine(&mut self) {
        if self.fenced() {
            self.engine = None;
        }
    }
    pub fn step(&mut self) -> Step<C> {
        #[cfg(test)]
        {
            self.state[5] = self.seed.passed(self.state[5] != 0, self.state[1] == 2) as u64;
            if self.seed == tests::Seed::OpenedSticks {
                self.state[7] = 1;
            }
            if self
                .served
                .as_ref()
                .is_some_and(|p| p.seed == tests::Seed::SupersededOnce)
            {
                self.state[14] = 0;
            }
            if self.seed == tests::Seed::ParkedInReplace
                && self.state[1] == 1
                && self.state[0] == 0
                && self.state[2] == 0
            {
                self.work[0] = self.work[1].take();
            }
        }
        let mut action = ffi::pw_step(&mut self.state).unwrap();
        let tag = u32::try_from(self.state[18]).unwrap();
        #[cfg(test)]
        if self.seed == tests::Seed::KeepsUnknown && tag == 3 && self.state[19] == 0 {
            action = 22;
        }

        if action == 5 {
            let result = self.engine.as_mut().unwrap().maintain();
            action = ffi::pw_origin(
                &mut self.state,
                5,
                result.as_ref().err().map(failure).unwrap_or(0),
                result.unwrap_or(false),
            )
            .unwrap();
            self.sync_engine();
        }
        if action == 2 {
            return Step::Owed;
        }
        if action == 4 {
            return Step::Idle;
        }
        let at = ffi::pw_kind(tag).unwrap() as usize;
        let CollectionWork { capability, mut op } = self.work[at].take().unwrap();
        let mut ready = None;
        #[cfg(test)]
        let seed = self.served.as_ref().map(|p| p.seed).unwrap_or_default();
        let reply = loop {
            let event = action;
            let mut why = 0;
            let mut more = false;
            let mut seq = 0;
            match event {
                0 => break ready.take().unwrap(),
                1 | 3 => {
                    self.sync_engine();
                    #[cfg_attr(not(test), allow(unused_mut))]
                    let mut slot = at;
                    #[cfg(test)]
                    {
                        if let Some(p) = self.served.as_mut() {
                            p.waited = action == 3;
                        }
                        if self.seed == tests::Seed::ParkedInReplace && tag == 0 {
                            self.state[0] = 0;
                            self.state[1] = 1;
                            slot = 1;
                        }
                    }
                    self.work[slot] = Some(CollectionWork { capability, op });
                    return if action == 1 {
                        Step::Ran
                    } else {
                        Step::Waiting
                    };
                }
                6 | 7 | 8 => {
                    let engine = self.engine.as_mut().unwrap();
                    let reply = match &op {
                        CollectionOp::Open { app_id, name } => {
                            CollectionReply::Opened(OriginPort::open(engine, app_id, name))
                        }
                        CollectionOp::Read { from, limit } => {
                            CollectionReply::Read(OriginPort::read(engine, from, false, *limit))
                        }
                        CollectionOp::Edit(edit) => {
                            CollectionReply::Edited(OriginPort::edit(engine, edit.clone()))
                        }
                        _ => unreachable!(),
                    };
                    why = outcome(&reply);
                    ready = Some(reply);
                }
                9 | 27 => break refused(&op, OriginRefusal::RecoveryRequired),
                10 => {
                    more = self.engine.as_ref().unwrap().maintenance_owed();
                    why = more as u32;
                }
                11 => {
                    let result = self.engine.as_mut().unwrap().maintain();
                    why = result.as_ref().err().map(failure).unwrap_or(0);
                    more = result.unwrap_or(false);
                }
                12 => {
                    if let Err(e) = self.reopen() {
                        why = reopen_code(&e);
                    }
                }
                13 => {
                    let CollectionOp::Open { app_id, name } = &op else {
                        unreachable!()
                    };
                    if ffi::pw_checked(
                        0,
                        same(app_id, self.partition.app_id) && same(name, self.partition.name),
                        true,
                    )
                    .unwrap()
                        == 29
                    {
                        break refused(&op, OriginRefusal::Descriptor);
                    }
                    let r = self
                        .served
                        .as_ref()
                        .unwrap()
                        .served
                        .head(self.engine.as_ref().unwrap());
                    why = r.as_ref().err().map(failure).unwrap_or(0);
                    ready = Some(CollectionReply::Opened(r.map_err(served::port)));
                }
                14 => {
                    let CollectionOp::Read { from, limit } = &op else {
                        unreachable!()
                    };
                    if ffi::pw_checked(2, true, *from == exact_collection_api::Cut::Low).unwrap()
                        == 30
                    {
                        break refused(
                            &op,
                            OriginRefusal::InvalidWindow(exact_collection_api::Invalid::Span),
                        );
                    }
                    let part = self.served.as_ref().unwrap();
                    let engine = self.engine.as_mut().unwrap();
                    #[cfg(test)]
                    if part.waited && seed == tests::Seed::DoubleAttempt {
                        let _ = part.served.read(engine, *limit);
                    }
                    let r = part.served.read(engine, *limit);
                    why = r.as_ref().err().map(failure).unwrap_or(0);
                    ready = Some(CollectionReply::Read(r.map_err(served::port)));
                }
                15 => {
                    let CollectionOp::Replace { rows } = &op else {
                        unreachable!()
                    };
                    why = (!self.served.as_ref().unwrap().served.ranks(rows)) as u32;
                    #[cfg(test)]
                    if seed == tests::Seed::TiedPositions {
                        why = 0;
                    }
                }
                16 | 17 => {
                    let r = self
                        .served
                        .as_ref()
                        .unwrap()
                        .served
                        .head(self.engine.as_ref().unwrap());
                    why = r.as_ref().err().map(failure).unwrap_or(0);
                    if let Ok(h) = &r {
                        seq = h.seq;
                    }
                    ready = Some(CollectionReply::Replaced(r.map_err(ReplaceRefusal::Store)));
                }
                18 => {
                    let CollectionOp::Replace { rows } = &mut op else {
                        unreachable!()
                    };
                    let grant = ffi::pw_grant_number(&self.state).unwrap();
                    let seq = self.state[20];
                    let part = self.served.as_ref().unwrap().served;
                    let engine = self.engine.as_mut().unwrap();
                    #[cfg_attr(not(test), allow(unused_mut))]
                    let mut r = part.commit(engine, grant, seq, rows);
                    #[cfg(test)]
                    if seed == tests::Seed::CommitTwice {
                        if let Ok(ref mut ack) = r {
                            self.state[10] += 1;
                            if let Ok(extra) = part.commit(engine, grant + 1, ack.seq + 1, rows) {
                                *ack = extra;
                            }
                        }
                    }
                    why = r.as_ref().err().map(failure).unwrap_or(0);
                    ready = Some(CollectionReply::Replaced(
                        r.map(|a| exact_collection_door::OriginHead {
                            seq: a.seq,
                            last_op: None,
                        })
                        .map_err(ReplaceRefusal::Store),
                    ));
                }
                21 => break refused(&op, OriginRefusal::Store(StoreWhy::OpenAsCurrentWriter)),
                22 => break CollectionReply::Replaced(Err(ReplaceRefusal::NotOpened)),
                23 => {
                    break CollectionReply::Replaced(Err(ReplaceRefusal::Store(
                        exact_collection_api::Refusal::WrongPage,
                    )));
                }
                24 => {
                    break CollectionReply::Replaced(Err(ReplaceRefusal::Store(
                        exact_collection_api::Refusal::Exhausted,
                    )));
                }
                25 => break refused(&op, OriginRefusal::Store(StoreWhy::RetryWhenAvailable)),
                26 => break refused(&op, OriginRefusal::Store(StoreWhy::ReopenStore)),
                28 => panic!("a served unit"),
                _ => unreachable!("request {event}"),
            }
            #[cfg(test)]
            {
                if seed == tests::Seed::SettleUnknown
                    && (event == 12 || event == 16)
                    && why != 0
                    && self.state[11] != 0
                {
                    break CollectionReply::Replaced(Err(ReplaceRefusal::Port(
                        OriginRefusal::Store(StoreWhy::ReopenStore),
                    )));
                }
                if self.seed == tests::Seed::SupersededWaits
                    && event == 12
                    && why == 11
                    && self.state[11] != 0
                {
                    why = 1;
                }
                if (seed == tests::Seed::AnswerFailedOpen && event == 13)
                    || (seed == tests::Seed::AnswerFailedRead && event == 14)
                {
                    why = 0;
                }
                if seed == tests::Seed::UnattemptedAck
                    && event == 17
                    && ffi::pw_passing(why).unwrap()
                {
                    self.state[11] = 1;
                    self.state[12] = 0;
                }
                if seed == tests::Seed::SharedCount {
                    self.state[15 + at] = self.state[15];
                }
                if seed == tests::Seed::Unbounded {
                    self.state[15 + at] = 0;
                }
                if self.seed == tests::Seed::NoRetry && event == 8 {
                    self.state[6] = 1;
                }
            }
            action = dispatch(&mut self.state, event, why, if more { 1 } else { seq });
            #[cfg(test)]
            {
                if seed == tests::Seed::SharedCount {
                    self.state[15] = self.state[15 + at];
                }
                if event == 11 && self.state[6] > 0 {
                    self.state[6] = 1 + self.seed.spent((self.state[6] - 1) as usize, more) as u64;
                }
            }
        };
        let code = outcome(&reply);
        #[cfg(test)]
        let prior = self.state;
        ffi::pw_finish(&mut self.state, code == 0, code).unwrap();
        #[cfg(test)]
        {
            if self.seed == tests::Seed::KeepsUnknown {
                self.state[11] = prior[11];
            }
            if self.seed == tests::Seed::OpenedSticks {
                self.state[3] |= prior[3];
            }
            if seed == tests::Seed::SharedCount {
                self.state[15] = 0;
            }
            if let Some(p) = self.served.as_mut() {
                p.waited = false;
            }
        }
        self.sync_engine();
        Step::Answered(Answer::Origin { capability, reply })
    }
    fn settled_step(&mut self) -> Step<C> {
        let posted = self.work[1].as_ref().and_then(|w| match &w.op {
            CollectionOp::Edit(e) => Some((e.expected_head, e.op)),
            _ => None,
        });
        let mut step = self.step();
        if let (Step::Answered(Answer::Origin { reply, .. }), Some((before, op))) =
            (&mut step, posted)
        {
            if ffi::pw_confirm(outcome(reply), matches!(reply,CollectionReply::Edited(EditDelivery::Reconcile{op:reported}) if *reported==op)).unwrap() {
                let CollectionReply::Edited(delivery) = reply else {
                    unreachable!()
                };
                let mut event = 0;
                let mut head = exact_collection_door::OriginHead::default();
                loop {
                    let action = ffi::pw_settle(
                        &mut self.state,
                        event,
                        before.seq,
                        head.seq,
                        head == before,
                        head.last_op == Some(op),
                    )
                    .unwrap();
                    event = match action {
                        0 => {
                            self.sync_engine();
                            break;
                        }
                        1 => match self.reopen().and_then(|()| {
                            OriginPort::head(self.engine.as_mut().unwrap()).map_err(Refused::Origin)
                        }) {
                            Ok(value) => {
                                head = value;
                                2
                            }
                            Err(_) => 1,
                        },
                        2 => {
                            *delivery = EditDelivery::Answer(EditReply::Refused {
                                op,
                                why: OriginRefusal::Store(StoreWhy::RetryWhenAvailable),
                            });
                            break;
                        }
                        3 => match self.engine.as_mut().unwrap().confirm_origin(head) {
                            Ok(()) => 3,
                            Err(OriginRefusal::Store(StoreWhy::ReopenStore)) => 4,
                            Err(_) => 1,
                        },
                        4 => {
                            *delivery = EditDelivery::Answer(EditReply::Committed { op, head });
                            break;
                        }
                        _ => unreachable!(),
                    };
                }
            }
        }
        step
    }
}
fn retired<C>(CollectionWork { capability, .. }: CollectionWork<C>) -> Answer<C> {
    Answer::Origin {
        capability,
        reply: replaced_read(),
    }
}

pub fn replaced_read() -> CollectionReply {
    match ffi::pw_retired().unwrap() {
        1 => CollectionReply::Read(Err(OriginRefusal::Store(StoreWhy::RetryWhenAvailable))),
        _ => unreachable!(),
    }
}
#[derive(Clone, Copy)]
enum Selection {
    Origin(CollectionId),
    Served(served::Served),
}

fn select(partition: Partition<'_>, paged: bool) -> Result<(Selection, served::Lookups), Refused> {
    let Partition {
        schema,
        app_id,
        name,
        origin_links,
    } = partition;
    let mut lookups = served::Lookups::default();
    let catalog = check_catalog(schema, app_id, name, origin_links.is_some());
    let code = match &catalog {
        Ok(_) => 0,
        Err(OriginRefusal::SourceAssigned) => 1,
        Err(_) => 2,
    };
    let selection = match (ffi::pw_select(paged, code).unwrap(), catalog) {
        (0, Ok(collection)) => Selection::Origin(collection.id),
        (1, _) => {
            let served = served::Served::of(schema, app_id, name, &mut lookups);
            Selection::Served(served.ok_or(Refused::Partition(OriginRefusal::SourceAssigned))?)
        }
        (2, Err(why)) => return Err(Refused::Partition(why)),
        (3, _) => return Err(Refused::NotServed),
        _ => unreachable!(),
    };
    Ok((selection, lookups))
}

fn absolute_path(path: &Path) -> Result<PathBuf, Refused> {
    std::path::absolute(path).map_err(|why| Refused::Store(Refusal::HostFailure(why.to_string())))
}

fn open_next_checked<D: StoreDirectory, T>(
    directory: &D,
    path: &Path,
    mut prepare: impl FnMut(&dyn StoreRead) -> Result<(T, OpenDecision), Refused>,
) -> Result<(D::Handle, Epoch, T), Refused> {
    let mut admission = None;
    let opened = directory
        .open_next_when(path, &mut |store| match prepare(store) {
            Ok((prepared, decision)) => {
                admission = Some(Ok(prepared));
                decision
            }
            Err(why) => {
                admission = Some(Err(why));
                OpenDecision::Reject
            }
        })
        .map_err(Refused::Store)?;
    let decision = match &admission {
        None => 0,
        Some(Ok(_)) => 1,
        Some(Err(_)) => 2,
    };
    match (
        ffi::pw_admission(opened.is_some(), decision).unwrap(),
        opened,
        admission,
    ) {
        (1, Some((handle, epoch)), Some(Ok(prepared))) => Ok((handle, epoch, prepared)),
        (2, _, Some(Err(e))) => Err(e),
        _ => Err(Refused::Store(Refusal::CannotRecover(message(8, 0)))),
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod cost_tests;

#[cfg(test)]
mod seeds_tests;

#[cfg(test)]
mod repairs_tests;

#[cfg(test)]
mod session_tests;

#[cfg(test)]
mod worker_tests;

#[cfg(test)]
mod worker_order_tests;

#[cfg(test)]
mod law_tests;

#[cfg(test)]
mod served_tests;

#[cfg(test)]
mod served_outcome_tests;

#[cfg(test)]
mod served_settles_tests;

#[cfg(test)]
mod served_faults_tests;

#[cfg(test)]
mod served_lost_tests;

#[cfg(test)]
mod close_tests;

#[cfg(test)]
mod served_refusals_tests;

fn failure(why: &exact_collection_api::Refusal) -> u32 {
    use exact_collection_api::Refusal::*;
    match why {
        Busy => 1,
        HostFailure => 2,
        LostAuthority => 3,
        LostReply => 4,
        Full => 5,
        DamagedStore => 6,
        IncompatibleStore => 7,
        SchemaChanged => 8,
        _ => 9,
    }
}
fn dispatch(state: &mut [u64; 24], event: u32, why: u32, value: u64) -> u32 {
    // Rust increments grants with ordinary arithmetic. On the carry path
    // publish only after this profile's overflow check has succeeded.
    if state[10] == u64::MAX {
        let mut next = *state;
        let action = ffi::pw_dispatch(&mut next, event, why, value).unwrap();
        if next[10] == 0 {
            let _ = state[10] + 1;
        }
        *state = next;
        return action;
    }
    ffi::pw_dispatch(state, event, why, value).unwrap()
}

fn same(a: &str, b: &str) -> bool {
    let (mut a, mut b) = (a.as_bytes(), b.as_bytes());
    loop {
        let (x, xs) = a.split_at(a.len().min(65536));
        let (y, ys) = b.split_at(b.len().min(65536));
        if !ffi::pw_same(x, y).unwrap() {
            return false;
        }
        if xs.is_empty() && ys.is_empty() {
            return true;
        }
        (a, b) = (xs, ys);
    }
}
fn admit(op: &CollectionOp, paged: bool) -> Result<SlotKind, Refused> {
    let limit = match op {
        CollectionOp::Read { limit, .. } => *limit,
        _ => 0,
    };
    match ffi::pw_admit(op.kind() as u32, limit as u64, paged).unwrap() {
        0 => Ok(SlotKind::Open),
        1 => Ok(SlotKind::Edit),
        2 => Ok(SlotKind::Read),
        6 => Err(Refused::ReadLimit(limit)),
        7 => Err(Refused::MigrationRequired),
        _ => unreachable!(),
    }
}

fn message(code: u32, arg: u64) -> String {
    let mut dst = [0; 160];
    let len = ffi::pw_message(code, arg, &mut dst).unwrap();
    String::from_utf8(dst[..len as usize].to_vec()).unwrap()
}
fn origin_code(why: &OriginRefusal) -> u32 {
    match why {
        OriginRefusal::Store(StoreWhy::RetryWhenAvailable) => 1,
        OriginRefusal::Store(StoreWhy::ReopenStore) => 2,
        OriginRefusal::RecoveryRequired => 3,
        _ => 9,
    }
}
fn outcome(reply: &CollectionReply) -> u32 {
    match reply {
        CollectionReply::Edited(EditDelivery::Reconcile { .. }) => 10,
        CollectionReply::Edited(EditDelivery::Answer(EditReply::Refused { why, .. }))
        | CollectionReply::Opened(Err(why))
        | CollectionReply::Read(Err(why))
        | CollectionReply::Replaced(Err(ReplaceRefusal::Port(why))) => origin_code(why),
        CollectionReply::Replaced(Err(ReplaceRefusal::Store(e))) => failure(e),
        CollectionReply::Replaced(Err(_)) => 9,
        _ => 0,
    }
}
fn reopen_code(why: &Refused) -> u32 {
    match why {
        Refused::Store(Refusal::Superseded { .. }) => 11,
        Refused::Store(Refusal::Busy) => 1,
        Refused::Store(Refusal::HostFailure(_)) => 2,
        Refused::Origin(e) => origin_code(e),
        _ => 9,
    }
}
fn refused(op: &CollectionOp, why: OriginRefusal) -> CollectionReply {
    match op {
        CollectionOp::Open { .. } => CollectionReply::Opened(Err(why)),
        CollectionOp::Read { .. } => CollectionReply::Read(Err(why)),
        CollectionOp::Replace { .. } => CollectionReply::Replaced(Err(ReplaceRefusal::Port(why))),
        CollectionOp::Edit(e) => {
            CollectionReply::Edited(EditDelivery::Answer(EditReply::Refused { op: e.op, why }))
        }
        _ => unreachable!(),
    }
}
