use exact_collection_api::origin::StoreWhy;
use exact_collection_api::Descriptor;
use exact_collection_door::{
    CollectionOp, CollectionReply, CollectionWork, EditDelivery, EditReply, OriginRefusal,
    ReplaceRefusal,
};
use exact_engine_api::Verdict;
use exact_partition_writer::{
    Answer, NotPosted, OriginLinks, Posted, Refused, Report, Start, Worker,
};
use exact_plan::collection::{Admission, CollectionPlan, Declaration, SelectCollection};
use exact_store_api::{Epoch, StoreDirectory};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use std::{borrow::Borrow, fmt::Debug};

mod refused;
pub use refused::{Retry, StartRefused, Why};

mod k {
    include!(concat!(env!("OST_LIB"), "/ost.rs"));
}
mod drive;
mod tags;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
#[track_caller]
fn deadline(since: Instant, wait: Duration) -> Instant {
    let at = since.checked_add(wait);
    match k::ost_deadline(at.is_some()).unwrap() {
        0 => at.unwrap(),
        97 => panic!("overflow when adding duration to instant"),
        _ => unreachable!(),
    }
}
fn width(len: usize) -> u32 {
    let value = u64::try_from(len).unwrap();
    let n = k::ost_width(value).unwrap();
    assert_eq!(u64::from(n), value, "length exceeds the K slice ABI");
    n
}
fn absolute(path: &Path) -> bool {
    let bytes = path.as_os_str().as_bytes();
    k::ost_absolute(&bytes[..bytes.len().min(1)]).unwrap()
}

// A loan is bounded independently of the total size of a native result.
fn copy_chunks(src: &[u8], dst: &mut [u8]) {
    assert_eq!(src.len(), dst.len());
    for (from, to) in src.chunks(65536).zip(dst.chunks_mut(65536)) {
        assert_eq!(k::ost_chunk(from, to).unwrap(), width(from.len()));
    }
}
pub fn account_directory(base: &Path, key: &str) -> Result<PathBuf, StartRefused> {
    let bytes = base.as_os_str().as_bytes();
    let key = key.as_bytes();
    let refuse = |code| StartRefused {
        name: "origin".into(),
        path: base.into(),
        why: Why::from_code(code, "origin"),
    };
    let header = k::ost_path_header(absolute(base), u64::try_from(key.len()).unwrap()).unwrap();
    if header != 0 {
        return Err(refuse(header));
    }
    let dst = if k::ost_segmented(u64::try_from(bytes.len()).unwrap()).unwrap() {
        let mut suffix = [0u8; 81];
        let n = k::ost_suffix(*bytes.last().unwrap(), key, &mut suffix).unwrap();
        if n == 11 {
            return Err(refuse(n));
        }
        assert!(n > 11);
        let tail = &suffix[..usize::try_from(n).unwrap()];
        let mut dst = vec![0; bytes.len() + tail.len()];
        let (prefix, end) = dst.split_at_mut(bytes.len());
        copy_chunks(bytes, prefix);
        end.copy_from_slice(tail);
        dst
    } else {
        let size = k::ost_path_size(bytes, key).unwrap();
        if size == 10 || size == 11 {
            return Err(refuse(size));
        }
        assert!(size > 11);
        let mut dst = vec![0; usize::try_from(size).unwrap()];
        assert_eq!(k::ost_path(bytes, key, &mut dst).unwrap(), size);
        dst
    };
    Ok(std::ffi::OsString::from_vec(dst).into())
}
fn reason(account: bool) -> String {
    let mut dst = vec![0; 128];
    let n = k::ost_reason(account, &mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}
pub trait Collection {
    type Capability: Debug + Send + 'static;
    fn opening(&mut self) -> Option<CollectionWork<Self::Capability>>;
    fn take_collection_work(&mut self) -> Vec<CollectionWork<Self::Capability>>;
    fn deliver_collection(
        &mut self,
        capability: &Self::Capability,
        reply: CollectionReply,
    ) -> Verdict;
    fn close_served(&mut self);
    fn unsaved(&self) -> usize;
    fn unconfirmed(&self) -> usize;
    fn rollbacks_owed(&self) -> usize;
    fn unstored_replies(&self) -> usize;
    fn unshown_refusals(&self) -> usize;

    fn paged_worker<D, F>(
        launch: Start<F>,
        reply: impl Fn(Report<Self::Capability>) -> Result<(), Report<Self::Capability>>
            + Send
            + Sync
            + 'static,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Option<Result<Worker<Self::Capability>, Refused>>
    where
        D: StoreDirectory,
        F: FnOnce() -> D + Send + 'static,
    {
        drop((launch, reply, wake));
        None
    }
}

pub trait Door<C> {
    fn post(&self, work: Posted<C>) -> Result<(), Box<NotPosted<C>>>;
    fn pumped(&self);
    fn close(&self) -> Result<usize, Refused>;
}

pub trait AsyncClose {
    fn detach_on_drop(&mut self);
    fn worker_ended(&self) -> bool;
    fn begin_close(&mut self, closed: impl FnOnce(Result<usize, Refused>) + Send + 'static);
}

impl<C, W> AsyncClose for Worker<C, W> {
    fn detach_on_drop(&mut self) {
        Worker::detach_on_drop(self);
    }

    fn worker_ended(&self) -> bool {
        Worker::worker_ended(self)
    }

    fn begin_close(&mut self, closed: impl FnOnce(Result<usize, Refused>) + Send + 'static) {
        Worker::begin_close(self, closed);
    }
}

pub type Catalog = fn(&CollectionPlan, &str) -> Result<Descriptor<'static>, String>;

pub struct ProductLinks<S> {
    pub collection: S,
    pub writer: OriginLinks,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launched {
    pub app_id: String,
    pub epoch: Epoch,
}

pub struct Writer<C: Send + 'static> {
    worker: Option<Worker<C>>,
    mode: u32,
}

impl<C: Send + 'static> Writer<C> {
    pub fn into_worker(mut self) -> Worker<C> {
        self.mode = k::ost_writer(self.mode, 2).unwrap();
        let worker = self.worker.take();
        worker.expect("a writer holds its worker until it is dropped")
    }

    fn worker(&self) -> &Worker<C> {
        let worker = self.worker.as_ref();
        worker.expect("a writer holds its worker until it is dropped")
    }
}

impl<C: Send + 'static> AsyncClose for Writer<C> {
    fn detach_on_drop(&mut self) {
        self.mode = k::ost_writer(self.mode, 3).unwrap();
    }

    fn worker_ended(&self) -> bool {
        self.worker().worker_ended()
    }

    fn begin_close(&mut self, closed: impl FnOnce(Result<usize, Refused>) + Send + 'static) {
        self.worker().begin_close(closed);
    }
}

impl<C: Send + 'static> Door<C> for Writer<C> {
    fn post(&self, work: Posted<C>) -> Result<(), Box<NotPosted<C>>> {
        self.worker().post(work).map_err(Box::new)
    }
    fn pumped(&self) {
        self.worker().pumped()
    }
    fn close(&self) -> Result<usize, Refused> {
        self.worker().close()
    }
}

impl<C: Send + 'static> Drop for Writer<C> {
    fn drop(&mut self) {
        match k::ost_writer(self.mode, 0).unwrap() {
            0 => self.worker.take().unwrap().close_and_detach(),
            1 => drop(self.worker.take().unwrap().close()),
            2 => {}
            _ => unreachable!(),
        }
    }
}
pub fn start<D, F, E, S: SelectCollection>(
    collection: S,
    envelope: &[u8],
    path: PathBuf,
    directory: F,
    catalog: Catalog,
    silent: Duration,
    wake: impl Fn() + Send + Sync + 'static,
    open: impl FnOnce(Launched, S::Checked) -> Result<E, String> + 'static,
) -> Result<Starting<E>, StartRefused>
where
    D: StoreDirectory,
    F: FnOnce() -> D + Send + 'static,
    E: Collection,
    S::Checked: 'static,
{
    start_reading(
        CollectionPlan::decode_flat,
        |_| ProductLinks {
            collection,
            writer: None,
        },
        envelope,
        path,
        directory,
        catalog,
        silent,
        wake,
        open,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn start_reading<D, F, E, S: SelectCollection>(
    read: fn(&[u8], Admission) -> Result<CollectionPlan, exact_plan::collection::Error>,
    links: impl FnOnce(&Declaration) -> ProductLinks<S>,
    envelope: &[u8],
    path: PathBuf,
    directory: F,
    catalog: Catalog,
    silent: Duration,
    wake: impl Fn() + Send + Sync + 'static,
    open: impl FnOnce(Launched, S::Checked) -> Result<E, String> + 'static,
) -> Result<Starting<E>, StartRefused>
where
    D: StoreDirectory,
    F: FnOnce() -> D + Send + 'static,
    E: Collection,
    S::Checked: 'static,
{
    let plan = match k::ost_reader(0, true).unwrap() {
        1 => read(envelope, Admission::Open),
        _ => unreachable!(),
    };
    match k::ost_reader(1, plan.is_ok()).unwrap() {
        2 => Err(StartRefused::envelope(&path, plan.err().unwrap())),
        3 => {
            let plan = plan.unwrap();
            let product = links(plan.declaration());
            start_admitted(plan, product, path, directory, catalog, silent, wake, open)
        }
        _ => unreachable!(),
    }
}
pub fn check_installation_directory(
    plan: &CollectionPlan,
    path: &Path,
) -> Result<(), StartRefused> {
    let why = match k::ost_install(plan.account_partition().is_some(), false).unwrap() {
        0 => {
            let source = plan.plan().account_call();
            match k::ost_install(false, source.is_some()).unwrap() {
                0 => return Ok(()),
                6 => Why::AccountSource(source.unwrap().into()),
                _ => unreachable!(),
            }
        }
        code => Why::from_code(code, ""),
    };
    Err(StartRefused {
        name: plan.declaration().name.clone(),
        path: path.into(),
        why,
    })
}
pub fn start_admitted<D, F, E, S: SelectCollection>(
    plan: CollectionPlan,
    links: ProductLinks<S>,
    path: PathBuf,
    directory: F,
    catalog: Catalog,
    silent: Duration,
    wake: impl Fn() + Send + Sync + 'static,
    open: impl FnOnce(Launched, S::Checked) -> Result<E, String> + 'static,
) -> Result<Starting<E>, StartRefused>
where
    D: StoreDirectory,
    F: FnOnce() -> D + Send + 'static,
    E: Collection,
    S::Checked: 'static,
{
    admit(
        false, plan, links, path, directory, catalog, silent, wake, open,
    )
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountDirectory(PathBuf);

impl AccountDirectory {
    pub fn new(base: &Path, account_key: &str) -> Result<Self, StartRefused> {
        account_directory(base, account_key).map(Self)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

#[allow(clippy::too_many_arguments)]
pub fn start_account<D, F, E, S: SelectCollection>(
    plan: CollectionPlan,
    links: ProductLinks<S>,
    account: AccountDirectory,
    directory: F,
    catalog: Catalog,
    silent: Duration,
    wake: impl Fn() + Send + Sync + 'static,
    open: impl FnOnce(Launched, S::Checked) -> Result<E, String> + 'static,
) -> Result<Starting<E>, StartRefused>
where
    D: StoreDirectory,
    F: FnOnce() -> D + Send + 'static,
    E: Collection,
    S::Checked: 'static,
{
    admit(
        true, plan, links, account.0, directory, catalog, silent, wake, open,
    )
}
fn admit<D, F, E, S: SelectCollection>(
    account: bool,
    plan: CollectionPlan,
    links: ProductLinks<S>,
    path: PathBuf,
    directory: F,
    catalog: Catalog,
    silent: Duration,
    wake: impl Fn() + Send + Sync + 'static,
    open: impl FnOnce(Launched, S::Checked) -> Result<E, String> + 'static,
) -> Result<Starting<E>, StartRefused>
where
    D: StoreDirectory,
    F: FnOnce() -> D + Send + 'static,
    E: Collection,
    S::Checked: 'static,
{
    let name = plan.declaration().name.clone();
    let app_id = plan.plan().app_id.clone();
    let fail = |why| StartRefused {
        name: name.clone(),
        path: path.clone(),
        why,
    };
    let partition = plan.account_partition().is_some();
    let projected = plan.projected_order().is_some();
    let pages = plan.paging().is_some();
    let writer = links.writer.is_some();
    let step = |stage, p, s, ok| {
        k::ost_admit(
            stage,
            account,
            app_id.is_empty(),
            absolute(&path),
            p,
            projected,
            writer,
            s,
            pages,
            ok,
        )
        .unwrap()
    };
    let checked = match step(0, partition, false, true) {
        20 => links.collection.select(plan),
        1 => return Err(fail(Why::Envelope(reason(true)))),
        code => return Err(fail(Why::from_code(code, &name))),
    };
    let selected = checked
        .as_ref()
        .ok()
        .filter(|_| !account)
        .map(|x| x.borrow());
    let request = step(
        20,
        selected.is_some_and(|p: &CollectionPlan| p.account_partition().is_some()),
        false,
        checked.is_ok(),
    );
    let mut source = None;
    let request = match request {
        25 => {
            source = selected.unwrap().plan().account_call();
            step(25, false, source.is_some(), true)
        }
        other => other,
    };
    let schema = match request {
        21 => catalog(checked.as_ref().ok().unwrap().borrow(), &app_id),
        5 | 6 => {
            return Err(StartRefused {
                name: selected.unwrap().declaration().name.clone(),
                path,
                why: match request {
                    5 => Why::AccountDirectory,
                    _ => Why::AccountSource(source.unwrap().into()),
                },
            })
        }
        code => return Err(fail(Why::from_code(code, &name))),
    };
    let worker_kind = step(21, partition, false, schema.is_ok());
    if worker_kind == 3 {
        return Err(fail(Why::Catalog(schema.err().unwrap())));
    }
    let (send, reports) = mpsc::channel();
    let answers = send.clone();
    let reply = move |report| send.send(report).map_err(|e| e.0);
    let launch = |schema| Start {
        directory,
        path: path.clone(),
        schema,
        origin_links: links.writer,
        app_id: app_id.clone(),
        name: name.clone(),
    };
    let worker = match worker_kind {
        22 => Worker::start_reporting(launch(schema.unwrap()), reply, wake),
        23 => {
            let worker = E::paged_worker(launch(schema.unwrap()), reply, wake);
            match step(23, partition, false, worker.is_some()) {
                24 => worker.unwrap(),
                code => return Err(fail(Why::from_code(code, &name))),
            }
        }
        _ => unreachable!(),
    };
    match step(24, partition, false, worker.is_ok()) {
        7 => return Err(fail(Why::Store(worker.err().unwrap()))),
        24 => {}
        _ => unreachable!(),
    }
    let selection = checked.ok().unwrap();
    Ok(Starting {
        open: Some(Box::new(move |l| open(l, selection))),
        engine: None,
        phase: 0,
        writer: Writer {
            worker: worker.ok(),
            mode: 0,
        },
        reports,
        answers,
        name,
        path,
        app_id,
        silent,
        since: Instant::now(),
    })
}

pub struct Starting<E: Collection> {
    open: Option<Box<dyn FnOnce(Launched) -> Result<E, String>>>,
    engine: Option<E>,
    phase: u32,
    writer: Writer<E::Capability>,
    reports: mpsc::Receiver<Report<E::Capability>>,
    answers: mpsc::Sender<Report<E::Capability>>,
    name: String,
    path: PathBuf,
    app_id: String,
    silent: Duration,
    since: Instant,
}
pub enum Progress<E: Collection> {
    Waiting(Starting<E>),
    Ready(Started<E>),
    Refused(StartRefused),
}
impl<E: Collection> Starting<E> {
    pub fn joining(mut self) -> Self {
        self.writer.mode = k::ost_writer(self.writer.mode, 1).unwrap();
        self
    }
    pub fn deadline(&self) -> Instant {
        deadline(self.since, self.silent)
    }
    pub fn pump(mut self) -> Progress<E> {
        let mut action = k::ost_launch(self.phase, 0).unwrap();
        let mut epoch = None;
        let mut origin = None;
        let mut opening = None;
        let mut worker_error = None;
        let mut engine_error = None;
        let why = loop {
            let completion = match action {
                20 | 32 => {
                    self.writer.pumped();
                    0
                }
                21 | 27 => match self.reports.try_recv() {
                    Err(_) => 0,
                    Ok(Report::Launched(Ok(e))) => {
                        epoch = Some(e);
                        1
                    }
                    Ok(Report::Launched(Err(e))) => {
                        worker_error = Some(e);
                        2
                    }
                    Ok(Report::Answered(Answer::Origin {
                        reply: CollectionReply::Opened(result),
                        ..
                    })) => match result {
                        Ok(_) => 3,
                        Err(e) => {
                            let tag = tags::origin(&e);
                            origin = Some(e);
                            tag
                        }
                    },
                    _ => 99,
                },
                22 | 28 => {
                    let d = self.since.elapsed();
                    k::ost_time(
                        d.as_secs(),
                        d.subsec_nanos(),
                        self.silent.as_secs(),
                        self.silent.subsec_nanos(),
                    )
                    .unwrap() as u32
                }
                23 => match self.open.take().unwrap()(Launched {
                    app_id: self.app_id.clone(),
                    epoch: epoch.take().unwrap(),
                }) {
                    Ok(engine) => {
                        self.engine = Some(engine);
                        0
                    }
                    Err(e) => {
                        engine_error = Some(e);
                        1
                    }
                },
                24 => {
                    opening = self.engine.as_mut().unwrap().opening();
                    opening.is_some() as u32
                }
                25 => match self.writer.post(Posted::Origin(opening.take().unwrap())) {
                    Ok(()) => 0,
                    Err(e) => {
                        worker_error = Some(e.why);
                        1
                    }
                },
                26 => {
                    self.since = Instant::now();
                    0
                }
                29 => {
                    return Progress::Ready(Started::new(
                        self.engine.take().unwrap(),
                        self.writer,
                        self.reports,
                        self.answers,
                    ))
                }
                30 | 31 => {
                    self.phase = action - 30;
                    return Progress::Waiting(self);
                }
                4 => break Why::Engine(engine_error.unwrap()),
                7 => break Why::Store(worker_error.unwrap()),
                8 => break Why::Descriptor,
                9 => {
                    let OriginRefusal::OtherApp { app, name } = origin.unwrap() else {
                        unreachable!()
                    };
                    break Why::OtherApp { app, name };
                }
                12 => break Why::Silent,
                14 => break Why::Engine(reason(false)),
                17 => break Why::Store(Refused::Origin(origin.unwrap())),
                _ => unreachable!("out-of-order report"),
            };
            action = k::ost_launch(action, completion).unwrap();
        };
        Progress::Refused(StartRefused {
            name: self.name,
            path: self.path,
            why,
        })
    }
}
pub use drive::{CloseProgress, Closing, Ended, Started};
