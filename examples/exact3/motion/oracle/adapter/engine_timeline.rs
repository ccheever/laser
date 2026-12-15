//! Timeline projections. K owns the ordered index and seek decisions.
use super::{k, Engine, Property};
// DECLARATIONS
impl NamedTimeline {
    fn parts(self) -> (u32, u64, bool) {
        match self {
            Self::Source(s) => (0, s, false),
            Self::Scroll { scroller, x } => (1, scroller, x),
            Self::Inactive => (2, 0, false),
            Self::Missing => (3, 0, false),
        }
    }
}
#[derive(Debug)]
struct List<V> {
    keys: Vec<u64>,
    values: Vec<V>,
}
impl<V> Default for List<V> {
    fn default() -> Self {
        Self {
            keys: vec![],
            values: vec![],
        }
    }
}
impl<V> List<V> {
    fn index(&self, node: u64) -> Option<usize> {
        let i = k::motion_engine_timeline_bound(
            node,
            self.values.len().try_into().unwrap(),
            &self.keys,
        )
        .unwrap();
        (i != u32::MAX).then_some(i as usize)
    }
    fn get(&self, node: u64) -> Option<&V> {
        self.index(node).map(|i| &self.values[i])
    }
    fn put(&mut self, node: u64, v: Option<V>) -> Option<(usize, bool)> {
        loop {
            let n = self.values.len();
            let edit = k::motion_engine_set_animation_timeline(
                node,
                n.try_into().unwrap(),
                v.is_some(),
                &mut self.keys,
            )
            .unwrap();
            let i = edit as u32 as usize;
            match edit >> 32 {
                0 => return None,
                1 => {
                    self.values[i] = v.unwrap();
                    return Some((i, true));
                }
                2 => {
                    self.values.insert(i, v.unwrap());
                    return Some((i, true));
                }
                3 => {
                    self.values.remove(i);
                    return Some((i, false));
                }
                4 => {
                    assert_ne!(i, u32::MAX as usize);
                    self.keys.resize(i, 0);
                    self.values.reserve_exact(i - n);
                }
                _ => unreachable!(),
            }
        }
    }
}
#[derive(Debug, Default)]
pub(super) struct Timelines {
    sources: List<bool>,
    bound: List<(NamedTimeline, [f64; 2])>,
    scrolls: List<[f64; 2]>,
}
impl Timelines {
    pub(super) fn names(&self, node: u64) -> bool {
        self.sources.get(node).is_some()
            || self.bound.get(node).is_some()
            || self.scrolls.get(node).is_some()
    }
}
impl Engine {
    /// Choose a drag source axis.
    pub fn set_drag_timeline(&mut self, node: u64, x: Option<bool>) {
        (self.links.set_drag_timeline)(self, node, x)
    }
    pub(super) fn set_drag_timeline_full(&mut self, node: u64, x: Option<bool>) {
        if self.timelines.sources.put(node, x).is_some() {
            for i in 0..self.timelines.bound.values.len() {
                let (kind, source, _) = self.timelines.bound.values[i].0.parts();
                if k::motion_engine_set_drag_timeline(kind, source, node).unwrap() {
                    self.seek_timeline(i);
                }
            }
        }
    }
    /// Publish a new scroll position to consumers.
    pub fn set_scroll_offset(&mut self, scroller: u64, x: f64, y: f64) {
        (self.links.set_scroll_offset)(self, scroller, x, y)
    }
    pub(super) fn set_scroll_offset_full(&mut self, node: u64, x: f64, y: f64) {
        let old = self.timelines.scrolls.get(node).copied();
        let [a, b] = old.unwrap_or_default();
        if k::motion_engine_set_scroll_offset(x, y, old.is_some(), a, b).unwrap() {
            self.timelines.scrolls.put(node, Some([x, y]));
            for i in 0..self.timelines.bound.values.len() {
                let (kind, source, _) = self.timelines.bound.values[i].0.parts();
                if k::motion_scroll_consumer(kind, source, node).unwrap() {
                    self.seek_timeline(i);
                }
            }
        }
    }
    /// Bind an animation to a named timeline or release it.
    pub fn set_animation_timeline(
        &mut self,
        node: u64,
        binding: Option<(NamedTimeline, [f64; 2])>,
    ) {
        (self.links.set_animation_timeline)(self, node, binding)
    }
    pub(super) fn set_animation_timeline_full(
        &mut self,
        node: u64,
        binding: Option<(NamedTimeline, [f64; 2])>,
    ) {
        match self.timelines.bound.put(node, binding) {
            None => (),
            Some((i, true)) => self.seek_timeline(i),
            Some((_, false)) => {
                let now = self.sample_time();
                if let Some(plays) = self.animations.get_mut(&node) {
                    for p in plays {
                        let r = k::motion_timeline_unbind(
                            p.animation.paused,
                            p.hold.is_some(),
                            p.hold.unwrap_or_default(),
                            now,
                        )
                        .unwrap();
                        if r.present {
                            p.hold = None;
                            p.start = r.value;
                            p.pending = self.start_on_frame.then_some(now);
                        }
                    }
                }
                self.schedule_animations(node);
                self.join_clock_node(node);
            }
        }
    }
    /// Is this node bound to a named timeline?
    pub fn timeline_bound(&self, node: u64) -> bool {
        self.timelines.bound.index(node).is_some()
    }
    pub(super) fn forget_timelines(&mut self, node: u64) {
        self.timelines.sources.put(node, None);
        self.timelines.bound.put(node, None);
        self.timelines.scrolls.put(node, None);
    }
    pub(super) fn seek_timelines(&mut self) {
        (self.links.seek_timelines)(self)
    }
    pub(super) fn seek_timelines_full(&mut self) {
        for i in 0..self.timelines.bound.values.len() {
            self.seek_timeline(i);
        }
    }
    pub(super) fn seek_bound(&mut self, node: u64) {
        if let Some(i) = self.timelines.bound.index(node) {
            self.seek_timeline(i);
        }
    }
    fn seek_timeline(&mut self, i: usize) {
        let node = self.timelines.bound.keys[i];
        let (binding, [a, b]) = self.timelines.bound.values[i];
        let (kind, source, axis) = binding.parts();
        let drag = self.timelines.sources.get(source).copied();
        let offset = match binding {
            NamedTimeline::Source(_) => drag
                .and_then(|_| self.value(source, Property::Translate))
                .map(|v| [v.x, v.y]),
            NamedTimeline::Scroll { .. } => self.timelines.scrolls.get(source).copied(),
            _ => None,
        };
        let horizontal = if kind == 0 {
            drag.unwrap_or_default()
        } else {
            axis
        };
        let [x, y] = offset.unwrap_or_default();
        let progress =
            k::motion_timeline_progress(kind, offset.is_some(), horizontal, x, y, a, b).unwrap();
        let Some(plays) = self.animations.get_mut(&node) else {
            return;
        };
        let mut moved = false;
        for p in plays {
            let a = &p.animation;
            let result = k::motion_timeline_seek(
                progress.present,
                progress.value,
                p.hold.is_some(),
                p.hold.unwrap_or_default(),
                a.delay,
                a.duration,
                a.iterations,
            )
            .unwrap();
            p.pending = None;
            p.hold = Some(result.value);
            moved |= result.present;
        }
        self.animating.remove(&node);
        if moved {
            self.dirty_mask(node, self.play_mask(node, self.animation_plays(node), 3));
        }
    }
}
