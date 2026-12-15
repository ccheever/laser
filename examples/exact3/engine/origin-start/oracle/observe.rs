// These probes wrap fixture calls in a separate test target only. Run the
// original targets independently too, including the flat binary link check.
#![allow(dead_code)]
use exact_origin_start::*;
use exact_partition_writer::Refused;
use exact_plan::collection::{Admission, CollectionPlan, Declaration, SelectCollection};
use exact_store_api::StoreDirectory;
use std::{cell::Cell, io::Write, path::PathBuf, time::Duration};

pub fn record(text: impl std::fmt::Display) {
    let path = PathBuf::from(std::env::var_os("OST_EVENTS").unwrap())
        .join(std::thread::current().name().unwrap().replace("::", "-"));
    writeln!(
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .unwrap(),
        "{text}"
    )
    .unwrap();
}

fn why(w: &Why) -> u32 {
    match w {
        Why::Envelope(_) => 1,
        Why::NoAppId => 2,
        Why::Catalog(_) => 3,
        Why::Engine(_) => 4,
        Why::AccountDirectory => 5,
        Why::AccountSource(_) => 6,
        Why::Store(Refused::Partition(exact_collection_door::OriginRefusal::ProductLinks {
            ..
        })) => 305,
        Why::Store(Refused::Origin(_)) => 17,
        Why::Store(_) => 7,
        Why::Descriptor => 8,
        Why::OtherApp { .. } => 9,
        Why::Relative => 10,
        Why::AccountKey => 11,
        Why::Silent => 12,
    }
}
fn facts(plan: &CollectionPlan, account: bool, absolute: bool, writer: bool) -> String {
    format!(
        "{} {} {} {} {} {} {}",
        account as u8,
        plan.plan().app_id.is_empty() as u8,
        absolute as u8,
        plan.account_partition().is_some() as u8,
        plan.projected_order().is_some() as u8,
        writer as u8,
        plan.paging().is_some() as u8
    )
}
struct Selecting<'a, S>(S, &'a Cell<u8>);
impl<S: SelectCollection> SelectCollection for Selecting<'_, S> {
    type Checked = S::Checked;
    fn select(self, plan: CollectionPlan) -> Result<Self::Checked, String> {
        let result = self.0.select(plan);
        self.1.set(match &result {
            Err(_) => 1,
            Ok(x) => {
                let p: &CollectionPlan = std::borrow::Borrow::borrow(x);
                if p.plan().account_call().is_some() {
                    3
                } else {
                    2
                }
            }
        });
        result
    }
}
thread_local! {
    static CATALOG:Cell<Option<Catalog>>=const { Cell::new(None) };
    static RESULT:Cell<u8>=const { Cell::new(0) };
}
fn sampled(
    plan: &CollectionPlan,
    id: &str,
) -> Result<exact_collection_api::Descriptor<'static>, String> {
    let r = CATALOG.get().unwrap()(plan, id);
    RESULT.set(if r.is_ok() { 2 } else { 1 });
    r
}
fn report<E: Collection>(
    data: String,
    selected: u8,
    silent: Duration,
    r: &Result<Starting<E>, StartRefused>,
) {
    let result = r.as_ref().err().map_or(24, |e| why(&e.why));
    record(format!(
        "admit {data} {selected} {} {} {result}",
        RESULT.get(),
        silent.as_nanos()
    ));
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
    CATALOG.set(Some(catalog));
    RESULT.set(0);
    let selected = Cell::new(0);
    let data = CollectionPlan::decode_flat(envelope, Admission::Open)
        .map(|p| facts(&p, false, path.is_absolute(), false));
    let r = exact_origin_start::start(
        Selecting(collection, &selected),
        envelope,
        path,
        directory,
        sampled,
        silent,
        wake,
        move |l, x| {
            let epoch = l.epoch;
            let result = open(l, x);
            record(format!("open {epoch} {}", result.is_ok() as u8));
            result
        },
    );
    match data {
        Ok(info) => report(info, selected.get(), silent, &r),
        Err(e) => record(format!(
            "decode {} {}",
            matches!(e, exact_plan::collection::Error::ProductLinks { .. }) as u8,
            why(&r.as_ref().err().unwrap().why)
        )),
    }
    r
}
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
    CATALOG.set(Some(catalog));
    RESULT.set(0);
    let selected = Cell::new(0);
    let writer = Cell::new(false);
    let decoded = read(envelope, Admission::Open);
    let absolute = path.is_absolute();
    let r = exact_origin_start::start_reading(
        read,
        |d| {
            let l = links(d);
            writer.set(l.writer.is_some());
            ProductLinks {
                collection: Selecting(l.collection, &selected),
                writer: l.writer,
            }
        },
        envelope,
        path,
        directory,
        sampled,
        silent,
        wake,
        move |l, x| {
            let epoch = l.epoch;
            let result = open(l, x);
            record(format!("open {epoch} {}", result.is_ok() as u8));
            result
        },
    );
    let data = decoded.map(|p| facts(&p, false, absolute, writer.get()));
    match data {
        Ok(info) => report(info, selected.get(), silent, &r),
        Err(e) => record(format!(
            "decode {} {}",
            matches!(e, exact_plan::collection::Error::ProductLinks { .. }) as u8,
            why(&r.as_ref().err().unwrap().why)
        )),
    }
    r
}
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
    CATALOG.set(Some(catalog));
    RESULT.set(0);
    let selected = Cell::new(0);
    let data: Result<_, exact_plan::collection::Error> = Ok(facts(
        &plan,
        true,
        account.path().is_absolute(),
        links.writer.is_some(),
    ));
    let r = exact_origin_start::start_account(
        plan,
        ProductLinks {
            collection: Selecting(links.collection, &selected),
            writer: links.writer,
        },
        account,
        directory,
        sampled,
        silent,
        wake,
        move |l, x| {
            let epoch = l.epoch;
            let result = open(l, x);
            record(format!("open {epoch} {}", result.is_ok() as u8));
            result
        },
    );
    match data {
        Ok(info) => report(info, selected.get(), silent, &r),
        Err(e) => record(format!(
            "decode {} {}",
            matches!(e, exact_plan::collection::Error::ProductLinks { .. }) as u8,
            why(&r.as_ref().err().unwrap().why)
        )),
    }
    r
}
pub fn pump<E: Collection>(r: Progress<E>) -> Progress<E> {
    match &r {
        Progress::Ready(_) => record("progress 29"),
        Progress::Refused(e) => record(format!("progress {}", why(&e.why))),
        Progress::Waiting(_) => (),
    }
    r
}
fn counts(e: &Ended) {
    record(format!(
        "ended {} {} {} {} {}",
        e.unsaved,
        e.refused,
        e.unconfirmed,
        e.unstored_replies,
        e.store_close.is_some() as u8
    ))
}
pub fn end(e: Ended) -> Ended {
    counts(&e);
    e
}
pub fn close<E: Collection, D>(r: CloseProgress<E, D>) -> CloseProgress<E, D> {
    if let CloseProgress::Closed(e) = &r {
        counts(e)
    }
    r
}
