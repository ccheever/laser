// Exercise the very same adapter sources as the Cargo overlay, with
// a scratch binding that can return a default before one call into K.
#![allow(dead_code)]
extern crate alloc;
use exact_plan::PlanError;
mod bytes;
mod entry;
mod pool;
struct Schema;
#[path = "../../envelopes/oracle/adapter/collection.rs"]
mod collection;

fn main() {
    let name = "dashboard-2";
    assert_eq!(
        entry::entry_identifier(name),
        exact_plan::entry_identifier(name)
    );
    let mut serving = bytes::Writer::default();
    let mut oracle = exact_plan::bytes::Writer::default();
    assert_eq!(serving.is_empty(), oracle.is_empty());
    serving.string("Bücher");
    oracle.string("Bücher");
    serving.u32(0xfedcba98);
    oracle.u32(0xfedcba98);
    assert_eq!(serving.len(), oracle.len());
    let wire = serving.into_vec();
    let stock = oracle.into_vec();
    assert_eq!(wire, stock);
    let mut reader = bytes::Reader::new(&wire);
    let mut original = exact_plan::bytes::Reader::new(&stock);
    assert_eq!(reader.string(), original.string());
    assert_eq!(reader.u32(), original.u32());

    let mut compare = exact_plan::pool::Strings::default();
    let fresh = pool::Strings::default();
    assert_eq!(fresh.is_empty(), compare.is_empty());
    let data = b"\x01\x00\x00\x00\x03\x00\x00\x00abc";
    let mut read = bytes::Reader::new(data);
    let mut strings = pool::Strings::decode_nonempty(&mut read, data, None).unwrap();
    compare.push("abc");
    assert_eq!(strings.get(0), compare.get(0));
    strings.push("second");
    compare.push("second");
    assert_eq!(strings.len(), compare.len());
    assert_eq!(strings.iter().next_back(), compare.iter().next_back());
    strings.set(0, "replaced");
    compare.set(0, "replaced");
    assert_eq!(strings.get(0), compare.get(0));
    let cloned = strings.clone();
    assert_eq!(strings == cloned, compare == compare.clone());
    assert_eq!(format!("{strings:?}"), format!("{compare:?}"));
    assert_ne!(strings.identity(), cloned.identity());
    if std::env::var("PLAN_SKIP").unwrap().is_empty()
        || std::env::var("PLAN_SKIP").unwrap() == "plan_env_build"
    {
        collection::generate(&Schema);
    }
}
