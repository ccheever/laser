type ClipKey = [u32; 4];
type ClipId = u32;
#[derive(Default)]
struct MockRecords {
    next: u32,
    action: u32,
    freed: Option<u32>,
}
impl MockRecords {
    fn update_clip(&mut self, _: ClipId, _: [f32; 4]) {
        self.action = 3;
    }
    fn alloc_clip(&mut self, _: [f32; 4]) -> ClipId {
        self.action = 4;
        self.next += 1;
        self.next
    }
    fn free_clip(&mut self, id: ClipId) {
        self.freed = Some(id);
    }
}
#[derive(Default)]
struct Clips {
    clips: Vec<(ClipKey, ClipId, u32)>,
}
impl Clips {
    fn words(&self) -> Vec<u32> {
        let mut words = Vec::new();
        for &(key, _, n) in &self.clips {
            words.extend(key);
            words.push(n)
        }
        words
    }
}
fn clip_cases() {
    let mut state = Clips::default();
    let mut out = MockRecords::default();
    let mut owners = [None; 4];
    let a = fixture_clip();
    let b = [-0., a[1], a[2], a[3]];
    let c = [0., a[1], a[2], a[3]];
    let d = [a[0], a[1], a[2], a[3] + 1.];
    for (i, rect) in [
        (0, None),
        (0, Some(a)),
        (0, Some(a)),
        (1, Some(a)),
        (0, Some(b)),
        (2, Some(c)),
        (3, Some(d)),
        (1, Some(c)),
        (0, Some(d)),
        (1, None),
        (2, Some(a)),
        (3, None),
        (0, None),
        (2, None),
    ] {
        let old: Option<ClipKey> = owners[i];
        let before = state.words();
        let mut w = vec![
            state.clips.len() as u32,
            old.is_some() as u32,
            rect.is_some() as u32,
        ];
        w.extend(old.unwrap_or_default());
        w.extend(rect.unwrap_or_default().map(f32::to_bits));
        w.extend(before);
        out.action = 0;
        out.freed = None;
        let (id, key, release) = state.acquire_clip(&mut out, old, rect);
        owners[i] = key;
        let action = if out.action != 0 {
            out.action
        } else if id.is_none() {
            0
        } else if old == key {
            1
        } else {
            2
        };
        let index = |token| {
            state
                .clips
                .iter()
                .position(|&(_, id, _)| id == token)
                .unwrap() as u32
        };
        w.extend([
            id.map(index).unwrap_or_default(),
            action + 16 * release.is_some() as u32,
            state.clips.len() as u32,
        ]);
        w.extend(state.words());
        let prior = state.clips.clone();
        state.release_clip(&mut out, release);
        w.push(
            out.freed
                .map(|t| prior.iter().position(|&(_, id, _)| id == t).unwrap() as u32)
                .unwrap_or(u32::MAX),
        );
        w.extend(state.words());
        row("clip", &w);
    }
}
