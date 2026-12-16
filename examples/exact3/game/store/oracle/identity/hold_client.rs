#![allow(dead_code)]
include!(env!("STORE_OWNER"));
mod columns;
use columns::ColumnRoots;
use exact_game_store::{Class, Component, Kind, ListId, Listed, Store, Stored};
use std::ptr;

#[repr(transparent)]
#[derive(Clone, Copy)]
struct Value<const SLOT: u32>(u32);

impl<const SLOT: u32> Component for Value<SLOT> {
    const ID: u64 = 13;
    const LIST: ListId = ListId(7);
    const INDEX: u32 = SLOT;
    const CLASS: Class = Class::Derived;
    const LISTED: Listed = Listed::by_the_list_macro();
}
impl<const SLOT: u32> Stored for Value<SLOT> {}

fn fixture(rows: usize) -> Store {
    let kinds = vec![
        Kind::derived::<Value<0>>(13, "source", rows),
        Kind::derived::<Value<1>>(13, "derived", rows),
    ];
    let mut store = Store::new(rows, vec![(ListId(7), kinds)]);
    // SAFETY: both types are transparent wrappers over u32 with identical validity.
    unsafe { store.set_fallback::<Value<0>, Value<1>>() };
    store
}

fn test(rows: usize) {
    let store = fixture(rows);
    let other = fixture(rows);
    let columns = store.columns();
    let (source, derived) = (&columns[0], &columns[1]);
    assert!(ColumnRoots::bind(&store, Some(&other.columns()[1])).is_none());
    let outer = ColumnRoots::bind(&store, Some(derived)).unwrap();
    let inner = ColumnRoots::bind(&store, None).unwrap();
    assert!(ptr::eq(outer.via().unwrap(), derived));
    assert!(inner.via().is_none());
    assert!(inner.probe(0).is_none());
    assert!(inner.probe(1).is_none());
    assert!(inner.probe(3).is_none()); // source has no fallback
    assert!(inner.probe((2 << 32) | 2).is_none());

    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let none = u32::MAX;
    assert_eq!(s.gs_acquire(0, 19, false, true, &[], 0, 0).unwrap(), 0);
    // A pending shape must probe column 1, then the fallback at column 0.
    assert_eq!(
        s.gs_acquire(0, none, true, true, &[1], 0, 1).unwrap(),
        2 << 32
    );
    assert_eq!(s.gs_held(0, 1, 5).unwrap(), 1);
    let first = s.gs_probe(0, 1, 0, 0).unwrap();
    assert!(ptr::eq(inner.probe(first).unwrap(), derived));
    let fallback = s.gs_probe(0, 1, first as u32, 0).unwrap();
    assert!(ptr::eq(inner.probe(fallback).unwrap(), source));
    let end = s.gs_probe(0, 1, fallback as u32, 1).unwrap();
    assert_eq!(end, 1);
    assert!(inner.probe(end).is_none());
    let conflict = s.gs_resume(0, 0, 0, 2).unwrap();
    assert_eq!(conflict, 1 << 32);
    assert!(inner.probe(s.gs_probe(0, 1, 0, 0).unwrap()).is_none());
    assert!(ptr::eq(outer.via().unwrap(), derived));

    // Reuse the refused slot for a different shape. Retiring the outer
    // slot leaves a hole without invalidating the inner column.
    assert_eq!(s.gs_acquire(0, none, false, true, &[0], 0, 0).unwrap(), 1);
    assert_eq!(s.gs_release(0, 0).unwrap(), 2);
    assert!(outer.probe(s.gs_probe(0, 0, 0, 0).unwrap()).is_none());
    assert!(ptr::eq(
        inner.probe(s.gs_probe(0, 1, 0, 0).unwrap()).unwrap(),
        source
    ));
    assert_eq!(s.gs_release(0, 1).unwrap(), 0);
    assert!(inner.probe(s.gs_probe(0, 1, 0, 0).unwrap()).is_none());
    assert!(s.gs_empty(0).unwrap());
    s.destroy(0).unwrap();
}

fn main() {
    test(64);
    test(512);
    println!("column roots passed at 64 and 512");
}
