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
#[derive(Default)]
struct Playing(Vec<u64>);
impl Playing {
    fn binary_search(&self, i: &usize) -> Result<usize, usize> {
        self.0.binary_search(&(*i as u64))
    }
}
impl Palettes {
    fn active(&mut self, i: usize, playing: bool) {
        let scope = self.instances[i]
            .as_ref()
            .unwrap()
            .scope
            .map_or(0, |v| v.0 as u64 + 1);
        let n = self.playing.0.len();
        let g = self.deadlines.len() / 2;
        self.playing.0.push(0);
        self.deadlines.extend([0, 0]);
        let q = k::g3_animation_active(
            i as u32,
            scope,
            playing,
            n as u32,
            g as u32,
            &mut self.playing.0,
            &mut self.deadlines,
        )
        .unwrap();
        assert_eq!(q.status, 0);
        self.playing.0.truncate(q.completed as usize);
        self.deadlines.truncate(q.remaining as usize * 2);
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
