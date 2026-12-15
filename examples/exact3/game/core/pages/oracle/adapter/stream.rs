use super::*;
use crate::page_cells::encode;
use crate::pages_abi::{
    gc_paged_map_insert_hinted, gc_paged_map_sorted_reader, gc_pages_hint_live, GcPagesStream,
};

fn reply<K: Copy + Ord + 'static>(command: u32, stored: &K, query: &K) -> bool {
    match gc_pages_key_reply(command, encode(*stored), encode(*query)).unwrap() {
        0 => match command {
            1 => stored >= query,
            2 => stored < query,
            3 => stored == query,
            _ => unreachable!(),
        },
        1 => false,
        2 => true,
        _ => unreachable!(),
    }
}

impl<K: Data + Copy + Ord + 'static, V: Data + Copy + 'static> PagedMap<K, V> {
    pub fn sorted_reader(&self) -> impl FnMut(&K) -> Option<(V, u32)> + '_ {
        self.check();
        let mut entries = self.index.range(None, false).peekable();
        move |key| {
            let mut s = GcPagesStream::default();
            loop {
                let (present, reply) = match s.command {
                    0 => (true, false),
                    1..=3 => match entries.peek() {
                        None => (false, false),
                        Some(&(k, _)) => (true, reply(s.command, k, key)),
                    },
                    4 => {
                        entries.next();
                        (true, false)
                    }
                    5 => {
                        entries = self.index.range(Some(key), false).peekable();
                        (true, false)
                    }
                    6 => return entries.next().map(|(k, i)| (*self.at(k, i).1, i)),
                    _ => unreachable!(),
                };
                s = gc_paged_map_sorted_reader(s, present, reply).unwrap();
                if s.command == 0 {
                    return None;
                }
            }
        }
    }

    pub fn insert_hinted(&mut self, edits: impl Iterator<Item = (K, V, u32)>) {
        self.check();
        self.state = gc_pages_window(self.state, true).unwrap();
        let mut feed = edits.peekable();
        let mut s = GcPagesStream::default();
        loop {
            let Some(&(key, value, start)) = feed.peek() else {
                break;
            };
            s = gc_paged_map_insert_hinted(s, true, self.rows.is_some(), false, start, start)
                .unwrap();
            if s.command == 1 {
                let valid = self
                    .rows()
                    .get(s.offset)
                    .is_some_and(|r| reply(3, &r.key, &key));
                s = gc_paged_map_insert_hinted(s, true, true, valid, start, start).unwrap();
            }
            match s.command {
                2 => {
                    self.insert_row(key, value);
                    feed.next();
                }
                3 => {
                    let mut page = self.rows_mut().write_page(start).unwrap();
                    loop {
                        let hint = feed.peek().map(|e| e.2);
                        s = gc_paged_map_insert_hinted(
                            s,
                            hint.is_some(),
                            true,
                            false,
                            start,
                            hint.unwrap_or_default(),
                        )
                        .unwrap();
                        if s.command == 6 {
                            break;
                        }
                        let &(k, v, _) = feed.peek().unwrap();
                        let offset = s.offset;
                        let live =
                            gc_pages_hint_live(s.offset, page.len().try_into().unwrap()).unwrap();
                        let valid =
                            live && page.key(offset).is_some_and(|stored| reply(3, stored, &k));
                        s = gc_paged_map_insert_hinted(s, true, true, valid, start, hint.unwrap())
                            .unwrap();
                        if s.command == 6 {
                            break;
                        }
                        assert_eq!(s.command, 5);
                        page.write(offset, v);
                        feed.next();
                    }
                }
                _ => unreachable!(),
            }
        }
        self.state = gc_pages_window(self.state, false).unwrap();
    }
}
