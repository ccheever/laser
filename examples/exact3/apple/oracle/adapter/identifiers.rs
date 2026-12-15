use std::{ffi::c_void, ptr};
use crate::apple_names::host::Session as Storage;

#[derive(Default)]
pub struct Cursor {
    names: Names,
}

struct Names(Storage);

impl Default for Names {
    fn default() -> Self {
        let mut store = Storage::new(1).unwrap();
        store.create(0).unwrap();
        Self(store)
    }
}
impl Drop for Names {
    fn drop(&mut self) { self.0.destroy(0).unwrap(); }
}
#[cfg(test)]
impl Names {
    fn is_empty(&mut self) -> bool { self.0.empty(0).unwrap() }
}

fn publish<const EXCESS: bool>(
    state: &mut Cursor,
    mut query: impl FnMut(Option<(u64, u64)>, &mut dyn FnMut(u32, u32, &str)) -> Option<(u64, u64)>,
    mut emit: impl FnMut(u32, u32, Option<&str>),
) {
    let names = &mut state.names.0;
    let id = names.incarnation(0).unwrap();
    let since = crate::apple_k::apple_cursor_since(id).unwrap().then_some((id, names.epoch(0).unwrap()));
    let result = query(since, &mut |slot, node, name| {
        match names.visit(0, slot, node, name.as_bytes(), EXCESS).unwrap() {
            0 => (),
            1 => emit(slot, node, Some(name)),
            2 => emit(slot, node, None),
            _ => panic!("identifier storage exhausted"),
        }
    });
    if let Some((id, epoch)) = result {
        loop {
            let removal = names.finish(0, id, epoch).unwrap();
            if removal == 0 { break }
            emit((removal - 1) as u32, 0, None);
        }
    }
}
