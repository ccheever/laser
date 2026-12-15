extern crate ga_ffi as k;
fn result(code: u32) -> Result<(), Refused> {
    use Refused::*;
    if code == 840 {
        panic!("a seeded reader indexed outside its record");
    }
    if code == 0 {
        return Ok(());
    }
    Err([
        Short,
        Magic,
        Kind,
        Version,
        Field,
        Empty,
        Overflow,
        Length,
        Grid,
        Rect,
        Samples,
        Order,
        Place,
        Palette,
        Index,
        Digest,
        Unlike,
        Absent,
        Bound,
        UnsupportedEncoding,
    ][(code - 820) as usize])
}
fn output(mut write: impl FnMut(&mut [u8], &mut [u32]) -> u32) -> Result<Vec<u8>, Refused> {
    let mut size = [0];
    result(write(&mut [], &mut size))?;
    let mut out = Vec::new();
    out.try_reserve_exact(size[0] as usize)
        .map_err(|_| Refused::Bound)?;
    out.resize(size[0] as usize, 0);
    result(write(&mut out, &mut size))?;
    Ok(out)
}

use exact_game_core::{self as core_api, Component, List, ListId};
const LIST_NAME: &str = concat!(env!("CARGO_PKG_NAME"), "::", module_path!());
impl Component for Facts {
    const ID: u64 = fnv1a(<Self as core_api::data::Named>::NAME.as_bytes());
    const LIST: ListId = ListId(fnv1a(LIST_NAME.as_bytes()));
    const INDEX: u32 = 0;
    const CLASS: core_api::Class = core_api::Class::Saved;
    const LISTED: core_api::Listed = core_api::Listed::by_the_list_macro();
}
impl core_api::Saved for Facts {}
impl core_api::Resource for Facts {}

fn descriptors() -> ([u64; 12], [u8; 64]) {
    let mut rows = [0; 12];
    let mut text = [0; 64];
    assert_eq!(k::ga_list(&mut rows, &mut text).unwrap(), 0);
    (rows, text)
}
pub fn list() -> &'static List {
    use std::sync::OnceLock;
    static NAMES: OnceLock<[u8; 64]> = OnceLock::new();
    static RES: OnceLock<[core_api::ResourceEntry; 1]> = OnceLock::new();
    static LIST: OnceLock<List> = OnceLock::new();
    let (rows, text) = descriptors();
    let names = NAMES.get_or_init(|| text);
    let name = |i: usize| {
        std::str::from_utf8(&names[rows[i + 2] as usize..][..rows[i + 3] as usize]).unwrap()
    };
    assert_eq!(rows[5], Facts::ID);
    LIST.get_or_init(|| List {
        id: ListId(rows[1]),
        name: name(0),
        path: module_path!(),
        columns: &[],
        looks: &[],
        cues: &[],
        deadlines: None,
        resources: RES.get_or_init(|| [core_api::ResourceEntry::of::<Facts>(name(4), "Facts")]),
    })
}
pub fn register(mut registration: Registration) -> Registration {
    let (rows, _) = descriptors();
    let mut state = [0; 2];
    let mut ack = 0;
    loop {
        match k::ga_registration(&rows, &mut state, ack).unwrap() {
            0 => return registration,
            1 => {
                let item = list();
                registration = registration.list(item);
                ack = item.id.0;
            }
            2 => {
                registration = registration.supplied::<Facts>(resolve);
                ack = Facts::ID;
            }
            _ => unreachable!(),
        }
    }
}

fn capacity(n: usize, stride: u32, prefix: u32) -> Result<u32, Refused> {
    let mut length = [0];
    result(k::ga_capacity(n as u64, stride, prefix, &mut length).unwrap())?;
    Ok(length[0])
}
fn count(n: usize) -> Result<u32, Refused> {
    capacity(n, 1, 0)
}
