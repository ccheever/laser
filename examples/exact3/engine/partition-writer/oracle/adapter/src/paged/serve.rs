use super::PagedWriter;
use crate::ffi;
use crate::worker::{reporting, Report, Run, Serve, Served, SlotKind, Start};
use crate::{retired, Answer, Partition, Posted, Refused, Worker};
use exact_collection_door::{CollectionOp, CollectionWork};
use exact_store_api::{Epoch, StoreDirectory, MAX_BATCH_BYTES};

struct PagedServe<'a, D: StoreDirectory, C> {
    writer: PagedWriter<'a, D>,
    slots: [u64; 3],
    payloads: [Option<CollectionWork<C>>; 3],
}

fn admit<C>(Posted::Origin(work): &Posted<C>) -> Result<SlotKind, Refused> {
    crate::admit(&work.op, true)
}

impl<D: StoreDirectory, C: Send + 'static> Serve for PagedServe<'_, D, C> {
    type Work = Posted<C>;

    const OPEN_FIRST: bool = true;

    fn epoch(&self) -> Epoch {
        ffi::pw_epoch(&self.writer.state).unwrap()
    }

    fn accepts(&self, _kind: SlotKind) -> bool {
        true
    }

    fn post(&mut self, Posted::Origin(work): Posted<C>) -> Option<Answer<C>> {
        let tag = work.op.kind() as u32;
        let slot = ffi::pw_kind(tag).unwrap() as usize;
        let rc = ffi::pw_place(&mut self.slots, tag).unwrap();
        assert_ne!(rc, 2);
        let prior = self.payloads[slot].replace(work);
        match rc {
            1 => Some(retired(prior.unwrap())),
            _ => None,
        }
    }
    fn step(&mut self) -> Served<Answer<C>> {
        let tag = ffi::pw_take(&mut self.slots, false).unwrap();
        if tag == 5 {
            return match ffi::pw_idle(self.writer.maintain().unwrap_or(false)).unwrap() {
                2 => Served::Owed,
                4 => Served::Idle,
                _ => unreachable!(),
            };
        }
        let slot = ffi::pw_kind(tag).unwrap() as usize;
        let CollectionWork { capability, op } = self.payloads[slot].take().unwrap();
        Served::Answered(Answer::Origin {
            capability,
            reply: self.writer.answer(op),
        })
    }
    fn unanswered(&self) -> usize {
        ffi::pw_count(&self.slots).unwrap() as usize
    }
    fn close(self) -> Result<(), Refused> {
        self.writer.close()
    }
}

impl<C: Send + 'static> Worker<C> {
    pub fn start_paged<D, F>(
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
        let serve = move |path: &std::path::Path, run: Run<'_, Posted<C>, _, _>| {
            let partition = Partition {
                schema: &schema,
                app_id: &app_id,
                name: &name,
                origin_links,
            };
            let launched = PagedWriter::launch(
                directory(),
                path,
                partition,
                ffi::pw_limit().unwrap() as usize,
            );
            run.serve(launched.map(|writer| PagedServe {
                writer,
                slots: [0; 3],
                payloads: [None, None, None],
            }));
        };
        let mut worker = Self::start_serving(path, serve, reporting(reply), wake)?;
        worker.admit = admit;
        Ok(worker)
    }
}
