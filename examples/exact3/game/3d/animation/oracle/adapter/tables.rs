use g3_native as k;
type KeyRow = (Option<ViewId>, Owner);

fn owner_words(view: Option<ViewId>, owner: &Owner) -> ([u32; 5], &[u8]) {
    let scope = view.map_or(0, |v| v.0);
    match owner {
        Owner::Entity(e) => (
            [view.is_some() as u32, scope, 0, e.index, e.generation],
            &[],
        ),
        Owner::Instance { scope: (a, b), key } => ([view.is_some() as u32, scope, 1, *a, *b], key),
    }
}
fn seek<T>(rows: &[(KeyRow, T)], view: Option<ViewId>, owner: &Owner) -> Result<usize, usize> {
    let (target, bytes) = owner_words(view, owner);
    let mut q = k::g3_animation_seek(0, rows.len() as u32, &target, bytes, &[], &[]).unwrap();
    while q.detail == 1 {
        let (v, id) = &rows[q.completed as usize].0;
        let (row, text) = owner_words(*v, id);
        q = k::g3_animation_seek(
            (q.remaining >> 32) as u32,
            q.remaining as u32,
            &target,
            bytes,
            &row,
            text,
        )
        .unwrap();
    }
    match q.detail {
        2 => Ok(q.completed as usize),
        3 => Err(q.completed as usize),
        _ => panic!("invalid borrowed owner row"),
    }
}

#[derive(Default)]
struct Pending(Vec<(KeyRow, (crate::ModelLook, PayloadId))>);
impl Pending {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn keys(&self) -> impl Iterator<Item = &KeyRow> {
        self.0.iter().map(|r| &r.0)
    }
    fn contains_key(&self, key: &KeyRow) -> bool {
        seek(&self.0, key.0, &key.1).is_ok()
    }
    fn remove(&mut self, key: &KeyRow) {
        let pos = seek(&self.0, key.0, &key.1);
        if k::g3_animation_wait(2, 0, 0, pos.is_ok(), false, false).unwrap() == 3 {
            self.0.remove(pos.unwrap());
        }
    }
}
impl Palettes {
    fn active(&mut self, i: usize, playing: bool) {
        let scope = self.instances[i]
            .as_ref()
            .unwrap()
            .scope
            .map_or(0, |v| v.0 as u64 + 1);
        // Never lend an uninitialised prefix or expose a stale suffix.
        assert_eq!(self.play_index.active as usize, self.playing.len(), "active slot prefix");
        assert_eq!(self.play_index.words as usize, self.deadlines.len(), "deadline prefix");
        let n = self.play_index.active;
        let g = self.play_index.scopes;
        self.playing.push(0);
        self.deadlines.extend([0, 0]);
        let q = k::g3_animation_active(
            i as u32,
            scope,
            playing,
            n,
            g,
            &mut self.playing,
            &mut self.deadlines,
        )
        .unwrap();
        assert!(k::g3_playing_publish(
            &mut self.play_index, &q,
            self.playing.len().try_into().unwrap(), self.deadlines.len().try_into().unwrap(),
        ).unwrap());
        self.playing.truncate(self.play_index.active as usize);
        self.deadlines.truncate(self.play_index.words as usize);
    }
    fn find(&self, scope: Option<ViewId>, owner: &Owner) -> Option<usize> {
        seek(&self.keys, scope, owner).ok().map(|i| self.keys[i].1)
    }
    fn view_index(&mut self, id: ViewId) -> usize {
        self.scratch.ids.clear();
        self.scratch
            .ids
            .extend(self.views.iter().map(|v| u64::from(v.id.0)));
        k::g3_animation_locate(u64::from(id.0), &self.scratch.ids).unwrap() as usize
    }
}
impl Palettes {
    fn index(&self, handle: u64) -> Result<usize, ()> {
        let i = k::g3_animation_index(&self.handles, handle).unwrap();
        if i == u32::MAX {
            Err(())
        } else {
            Ok(i as usize)
        }
    }
}
fn scope_id(v: Option<ViewId>) -> u64 {
    v.map_or(0, |i| u64::from(i.0) + 1)
}
const REASONS: [Option<&str>; 6] = [
    None,
    Some("A-animate-capacity"),
    Some("A-animate-motion"),
    Some("A-animate-clip"),
    Some("A-animate-length"),
    Some("A-animate-values"),
];
fn reason(code: Option<&'static str>) -> u32 {
    REASONS.iter().position(|&c| c == code).unwrap() as u32
}
fn message(i: u32) -> Option<&'static str> {
    REASONS[i as usize]
}

impl Palettes {
    fn notify(&mut self, target: usize) {
        let handles: Vec<_> = self.instances.iter().map(|s| {
            s.as_ref().map_or(u32::MAX, |row| row.model as u32)
        }).collect();
        let mut first = 0;
        loop {
            let at = k::g3_animation_notify(&handles, target as u32, first).unwrap();
            if at == u32::MAX { break }
            self.pair(at as usize);
            first = at + 1;
        }
    }
}

#[cfg(debug_assertions)]
fn fresh_book() -> k::G3MotionBook {
    let mut book = k::G3MotionBook::default();
    assert!(k::g3_motion_clear(&mut book, true).unwrap());
    book
}
