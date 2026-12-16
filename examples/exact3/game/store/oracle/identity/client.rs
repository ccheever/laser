#![allow(dead_code)]
include!(env!("STORE_OWNER"));
mod witness;
use exact_game_render_core::Place;
use exact_game_store::{At, Class, Component, How, ListId, Listed, Wrote};
use host::Session;
use std::panic::Location;
use witness::Witnesses;

// Store::new can encounter a second concrete type with identical public IDs.
struct Alias;
impl Component for Alias {
    const ID: u64 = Place::ID;
    const LIST: ListId = Place::LIST;
    const INDEX: u32 = 7;
    const CLASS: Class = Class::Derived;
    const LISTED: Listed = Listed::by_the_list_macro();
}

fn bind<T: Component>(s: &mut Session, w: &mut Witnesses) -> u64 {
    let key = w.key::<T>();
    let accepted = s.gs_bind(0, key, T::ID, T::LIST.0, T::INDEX, T::CLASS as u32, 41).unwrap();
    assert!(accepted);
    key
}

fn intern(s: &mut Session, w: &mut Witnesses, loc: At) -> u32 {
    let id = s.gs_site(0, loc.file().as_bytes(), loc.line(), loc.column()).unwrap();
    assert!(w.retain(id, loc));
    id
}

fn main() {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut w = Witnesses::default();
    let first = bind::<Place>(&mut s, &mut w);
    let alias = bind::<Alias>(&mut s, &mut w);
    assert_ne!(first, alias);
    assert_eq!(first, bind::<Place>(&mut s, &mut w));
    assert!(!s.gs_bind(0, first, Place::ID, Place::LIST.0, 7, Class::Derived as u32, 41).unwrap());
    for (key, index, class) in [(first, Place::INDEX, Place::CLASS), (alias, Alias::INDEX, Alias::CLASS)] {
        let mut dst = [0; 4];
        assert!(s.gs_resolve(0, key, 41, &mut dst).unwrap());
        assert_eq!(dst, [Place::ID, Place::LIST.0, index as u64, class as u64]);
    }
    let a = Location::caller();
    let b = Location::caller();
    let id = intern(&mut s, &mut w, a);
    let mut queue = vec![id];
    let taken = std::mem::take(&mut queue);
    let next = intern(&mut s, &mut w, b);
    queue.push(next);
    assert_ne!(id, next);
    assert!(!w.retain(id, b));
    assert_eq!(intern(&mut s, &mut w, a), id);
    assert_eq!(w.resolve(u32::MAX), None);
    for (id, original) in [(taken[0], a), (queue[0], b)] {
        let at = w.resolve(id).unwrap();
        let mut file = vec![0; at.file().len()];
        let pos = s.gs_location(0, id, &mut file).unwrap();
        assert_eq!(pos, (u64::from(at.line()) << 32) | u64::from(at.column()));
        assert_eq!(file, at.file().as_bytes());
        let event = Wrote { component: Place::ID, index: 8, how: How::Changed, before: None, after: Some(vec![]), at };
        assert!(std::ptr::eq(event.at, original));
    }
    assert_eq!(s.gs_location(0, next + 1, &mut []).unwrap(), 0);
    s.destroy(0).unwrap();
    assert_eq!(w.resolve(id), Some(a));
    println!("two types and two locations");
}
