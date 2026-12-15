// Encode discriminants only. The policy over these tags lives in refused.lsrk.
use super::Why;
use exact_collection_door::OriginRefusal as O;
use exact_partition_writer::Refused as W;
use exact_store_api::Refusal as S;

pub fn origin(o: &O) -> u32 {
    match o {
        O::SourceAssigned => 301,
        O::IdCollision => 302,
        O::InvalidCatalog => 303,
        O::Descriptor => 304,
        O::ProductLinks { .. } => 305,
        O::OtherApp { .. } => 306,
        O::NotOpen => 307,
        O::Damaged => 308,
        O::RecoveryRequired => 309,
        O::EditSize(_) => 310,
        O::KeyPresent { .. } => 311,
        O::KeyMissing { .. } => 312,
        O::InvalidWrite { .. } => 313,
        O::InvalidWindow(_) => 314,
        O::Store(_) => 315,
    }
}
fn store(s: &S) -> u32 {
    match s {
        S::KeyOutOfBounds { .. } => 1,
        S::ReservedKey => 2,
        S::BatchOutOfBounds => 3,
        S::Superseded { .. } => 4,
        S::Busy => 5,
        S::Full => 6,
        S::HostFailure(_) => 7,
        S::AccessDenied(_) => 8,
        S::NotAByteStore => 9,
        S::UnsupportedFormat { .. } => 10,
        S::DifferentStoreKind { .. } => 11,
        S::DifferentPartition => 12,
        S::CannotRecover(_) => 13,
    }
}
pub fn tags(w: &Why) -> (u32, u32, u32, u32) {
    let kind = match w {
        Why::Envelope(_) => 1,
        Why::NoAppId => 2,
        Why::Catalog(_) => 3,
        Why::Engine(_) => 4,
        Why::AccountDirectory => 5,
        Why::AccountSource(_) => 6,
        Why::Store(writer) => {
            let (family, code, cause) = match writer {
                W::Store(s) => (1, store(s), 0),
                W::Partition(o) | W::Origin(o) => (
                    if matches!(writer, W::Partition(_)) {
                        2
                    } else {
                        3
                    },
                    origin(o),
                    if let O::Store(s) = o { *s as u32 } else { 0 },
                ),
                W::ReadLimit(_) => (4, 0, 0),
                W::Full => (5, 0, 0),
                W::Ended => (6, 0, 0),
                W::MigrationRequired => (7, 0, 0),
                W::SourceMigrationRequired(_) => (8, 0, 0),
                W::NotServed => (9, 0, 0),
                _ => (0, 0, 0),
            };
            return (7, family, code, cause);
        }
        Why::Descriptor => 8,
        Why::OtherApp { .. } => 9,
        Why::Relative => 10,
        Why::AccountKey => 11,
        Why::Silent => 12,
    };
    (kind, 0, 0, 0)
}
pub fn text(w: &Why) -> (std::borrow::Cow<'_, str>, &str) {
    match w {
        Why::Envelope(s) | Why::Catalog(s) | Why::Engine(s) | Why::AccountSource(s) => {
            (s.as_str().into(), "")
        }
        Why::OtherApp { app, name } => (name.as_ref().into(), app),
        Why::Store(w) => (w.to_string().into(), ""),
        _ => ("".into(), ""),
    }
}
