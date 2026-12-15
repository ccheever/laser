use crate::ffi;
#[cfg(test)]
use crate::READ_LIMIT;
use crate::{absolute_path, open_next_checked, select, Partition, Refused};
use exact_collection::{PagedCollection, ServedPages};
use exact_collection_api::{Anchor, Demand, Refusal};
use exact_collection_door::{
    CollectionOp, CollectionReply, OriginHead, OriginRefusal, OriginWindow, PageRefused,
    ReplaceRefusal,
};
pub use exact_collection_door::{PageAck, PageCommit};
#[cfg(test)]
use exact_store_api::{Epoch, MAX_BATCH_BYTES};
use exact_store_api::{OpenDecision, Refusal as StoreRefusal, StoreDirectory};
use std::{
    fmt,
    path::{Path, PathBuf},
};

mod load;
mod serve;
use load::Advance;

#[derive(Clone, Debug, PartialEq)]
pub enum PageRefusal {
    Writer(Refused),
    Store(Refusal),
    DifferentRows,
}

impl From<Refusal> for PageRefusal {
    fn from(why: Refusal) -> Self {
        Self::Store(why)
    }
}

impl fmt::Display for PageRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Writer(why) => why.fmt(f),
            Self::Store(why) => ReplaceRefusal::Store(why.clone()).fmt(f),
            Self::DifferentRows => f.write_str(&crate::message(7, 0)),
        }
    }
}

pub struct PagedWriter<'a, D: StoreDirectory> {
    directory: D,
    path: PathBuf,
    #[cfg(test)]
    epoch: Epoch,
    admitted: PagedCollection<'a>,
    collection: exact_collection_api::CollectionId,
    names: (&'a str, &'a str),
    state: [u64; 8],
    pages: Option<ServedPages<'a, D::Handle>>,
    #[cfg(test)]
    attempted_first: Option<(u64, u64)>,
    #[cfg(test)]
    pub(crate) wipe_on_refusal: bool,
    #[cfg(test)]
    pub(crate) unchecked_open: bool,
    #[cfg(test)]
    pub(crate) admit_seed: load::AdmitSeed,
}

impl<'a, D: StoreDirectory> PagedWriter<'a, D> {
    pub fn launch(
        directory: D,
        path: &Path,
        partition: Partition<'a>,
        limit: usize,
    ) -> Result<Self, Refused> {
        if !ffi::pw_batch(limit as u64).unwrap() {
            return Err(Refused::Store(StoreRefusal::BatchOutOfBounds));
        }
        let crate::Selection::Served(served) = select(partition, true)?.0 else {
            unreachable!();
        };
        let admitted = match ffi::pw_prepare(true, true, false).unwrap() {
            3 => PagedCollection::admit(
                partition.schema,
                served.source,
                partition.app_id,
                partition.name,
            )
            .map_err(crate::served::open_error)?,
            _ => unreachable!(),
        };
        let path = absolute_path(path)?;
        let opened = open_next_checked(&directory, &path, |store| {
            admitted
                .prepare_open(store)
                .map(|prepared| (prepared, OpenDecision::Accept))
                .map_err(crate::served::open_error)
        });
        let (handle, epoch, prepared) = match opened {
            Ok(opened) => opened,
            Err(why) => return Err(why),
        };
        let pages = prepared.attach(handle);
        Ok(Self {
            directory,
            path,
            #[cfg(test)]
            epoch,
            admitted,
            collection: served.collection,
            names: (partition.app_id, partition.name),
            state: {
                let mut s = [0; 8];
                ffi::pw_pages(&mut s, epoch, limit as u64).unwrap();
                s
            },
            pages: Some(pages),
            #[cfg(test)]
            attempted_first: None,
            #[cfg(test)]
            wipe_on_refusal: false,
            #[cfg(test)]
            unchecked_open: false,
            #[cfg(test)]
            admit_seed: load::AdmitSeed::None,
        })
    }

    fn pages(&mut self) -> Result<&mut ServedPages<'a, D::Handle>, PageRefusal> {
        if ffi::pw_access(self.pages.is_some(), false).unwrap() == 1 {
            let handle = self
                .directory
                .open(&self.path, ffi::pw_epoch(&self.state).unwrap())
                .map_err(|why| PageRefusal::Writer(Refused::Store(why)))?;
            self.pages = Some(
                self.admitted
                    .attach(handle)
                    .map_err(crate::served::open_error)
                    .map_err(PageRefusal::Writer)?,
            );
        }
        self.pages
            .as_mut()
            .ok_or_else(|| Refusal::LostAuthority.into())
    }

    pub fn read(&mut self, limit: usize) -> Result<OriginWindow, PageRefusal> {
        let after = ffi::pw_after(limit as u64).unwrap();
        if after == u32::MAX {
            return Err(PageRefusal::Writer(Refused::ReadLimit(limit)));
        }
        let demand = Demand {
            collection: self.collection,
            prefix: Vec::new(),
            anchor: Anchor::Start,
            before: 0,
            after,
            velocity_rows_per_second: 0.0,
        };
        let result = (|| {
            let (seq, rows) = self.pages()?.read(demand, limit)?;
            Ok(OriginWindow {
                head: head(seq),
                rows,
            })
        })();
        self.fence(&result, false);
        result
    }

    pub fn post_page(&mut self, input: PageCommit) -> Result<PageAck, PageRefusal> {
        let first = ffi::pw_first(input.page).unwrap();
        let result = self.commit(input);
        self.fence(&result, first);
        #[cfg(test)]
        if self.wipe_on_refusal && result.is_err() {
            self.wipe();
        }
        result
    }

    pub fn maintain(&mut self) -> Result<bool, PageRefusal> {
        let result = self.pages()?.maintain().map_err(Into::into);
        self.fence(&result, false);
        result
    }

    pub fn close(mut self) -> Result<(), Refused> {
        if ffi::pw_access(self.pages.is_some(), true).unwrap() == 3 {
            return Err(Refused::Origin(OriginRefusal::RecoveryRequired));
        }
        let pages = self
            .pages
            .take()
            .ok_or(Refused::Origin(OriginRefusal::RecoveryRequired))?;
        self.directory
            .close(pages.into_store())
            .map_err(Refused::Store)
    }

    fn fence<T>(&mut self, result: &Result<T, PageRefusal>, first: bool) {
        let why = result.as_ref().err().map(error).unwrap_or(0);
        if ffi::pw_finish_page(&mut self.state, first, why).unwrap() {
            self.pages = None;
        }
    }

    fn commit(&mut self, input: PageCommit) -> Result<PageAck, PageRefusal> {
        self.pages()?;
        let mut page = self.pages.as_mut().unwrap().page()?;
        let seq = page.head();
        let recovered = page.checkpoint();
        let prior = recovered
            .map(|c| [c.id, c.page as u64, c.next as u64])
            .unwrap_or_default();
        let live = ffi::pw_recover(&mut self.state, seq, prior[0], u32::try_from(prior[1]).unwrap()).unwrap();
        #[cfg(test)]
        {
            self.attempted_first = None;
        }
        let next = load::advance(
            recovered,
            &input,
            live,
            #[cfg(test)]
            self.admit_seed,
        )?;
        let next = match next {
            Advance::Retry(c) => return Ok(load::ack(c, seq)),
            Advance::Stage(c) => c,
        };
        page.rank_rows(input.rows, next)?;
        if !ffi::pw_ranked(&mut self.state, seq).unwrap() {
            return Err(Refusal::Exhausted.into());
        }
        let result = page.commit(input.next_token, self.state[1] as usize);
        let rc = ffi::pw_committed(
            &mut self.state,
            next.id,
            next.page,
            &prior,
            result.as_ref().err().map(crate::failure).unwrap_or(0),
        )
        .unwrap();
        #[cfg(test)]
        {
            self.attempted_first = (self.state[4] != 0).then_some((self.state[5], self.state[6]));
        }
        result?;
        let held = match rc {
            2 => self.pages()?.page()?.head(),
            1 => self.state[7],
            _ => unreachable!(),
        };
        Ok(load::ack(next, held))
    }

    pub fn answer(&mut self, op: CollectionOp) -> CollectionReply {
        use exact_collection_door::{EditDelivery, EditReply};
        let valid = match &op {
            CollectionOp::Open { app_id, name } => {
                crate::same(app_id, self.names.0) && crate::same(name, self.names.1)
            }
            CollectionOp::Read { from, .. } => *from == exact_collection_api::Cut::Low,
            _ => true,
        };
        #[cfg_attr(not(test), allow(unused_mut))]
        let mut s = self.state;
        #[cfg(test)]
        let valid = if self.unchecked_open {
            s[2] = 1;
            true
        } else {
            valid
        };
        match ffi::pw_door(&s, op.kind() as u32, valid).unwrap() {
            0 => {
                let head = self.read(0).map(|w| w.head).map_err(port);
                ffi::pw_opened(&mut self.state, head.is_ok()).unwrap();
                CollectionReply::Opened(head)
            }
            1 => {
                let CollectionOp::Read { limit, .. } = op else {
                    unreachable!()
                };
                CollectionReply::Read(self.read(limit).map_err(port))
            }
            2 => {
                let CollectionOp::CommitPage(page) = op else {
                    unreachable!()
                };
                CollectionReply::Paged(Box::new(self.post_page(*page).map_err(|why| {
                    match (ffi::pw_page_error(error(&why), true).unwrap(), why) {
                        (3, _) => PageRefused::DifferentRows,
                        (4, PageRefusal::Store(e)) => {
                            PageRefused::Replace(ReplaceRefusal::Store(e))
                        }
                        (_, e) => PageRefused::Replace(ReplaceRefusal::Port(port(e))),
                    }
                })))
            }
            4 => CollectionReply::Opened(Err(OriginRefusal::Descriptor)),
            5 => CollectionReply::Read(Err(OriginRefusal::NotOpen)),
            6 => CollectionReply::Read(Err(OriginRefusal::InvalidWindow(
                exact_collection_api::Invalid::Span,
            ))),
            7 => CollectionReply::Paged(Box::new(Err(PageRefused::Replace(
                ReplaceRefusal::NotOpened,
            )))),
            8 => CollectionReply::Replaced(Err(ReplaceRefusal::Store(Refusal::WrongPage))),
            9 => {
                let CollectionOp::Edit(edit) = op else {
                    unreachable!()
                };
                CollectionReply::Edited(EditDelivery::Answer(EditReply::Refused {
                    op: edit.op,
                    why: OriginRefusal::Descriptor,
                }))
            }
            _ => unreachable!(),
        }
    }
}

fn error(e: &PageRefusal) -> u32 {
    match e {
        PageRefusal::Writer(Refused::Origin(_) | Refused::Partition(_)) => 20,
        PageRefusal::DifferentRows => 21,
        PageRefusal::Writer(_) => 22,
        PageRefusal::Store(why) => crate::failure(why),
    }
}
fn port(why: PageRefusal) -> OriginRefusal {
    match (ffi::pw_page_error(error(&why), false).unwrap(), why) {
        (1, PageRefusal::Writer(Refused::Origin(e) | Refused::Partition(e))) => e,
        (2, _) => OriginRefusal::RecoveryRequired,
        (5, _) => OriginRefusal::Store(exact_collection_api::origin::StoreWhy::ReopenStore),
        _ => unreachable!(),
    }
}
fn head(seq: u64) -> OriginHead {
    OriginHead { seq, last_op: None }
}

#[cfg(test)]
#[path = "paged_tests.rs"]
mod paged_tests;
