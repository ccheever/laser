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
// Each allocation spans the capacity requested by K. No Rust keys,
// count, tags or payloads survive a call.
#[derive(Debug, Default)]
struct Rows(Vec<u64>);
impl Rows {
    fn len(&self) -> u32 {
        k::motion_timeline_count(&self.0).unwrap()
    }
    fn index(&self, node: u64) -> Option<u32> {
        let i = k::motion_engine_timeline_bound(node, &self.0).unwrap();
        (i != u32::MAX).then_some(i)
    }
    fn at(&self, i: u32) -> k::MotionTimelineRow {
        k::motion_timeline_read(i, &self.0).unwrap()
    }
    fn get(&self, node: u64) -> Option<k::MotionTimelineRow> {
        self.index(node).map(|i| self.at(i))
    }
    fn put(
        &mut self,
        node: u64,
        value: Option<((u32, u64, bool), [f64; 2])>,
    ) -> Option<(u32, bool)> {
        let ((kind, source, axis), [a, b]) = value.unwrap_or_default();
        let row = k::MotionTimelineRow {
            node,
            kind,
            source,
            axis,
            a,
            b,
        };
        loop {
            let result =
                k::motion_engine_set_animation_timeline(&row, value.is_some(), &mut self.0)
                    .unwrap();
            match result.code {
                0 => return None,
                1 | 2 => return Some((result.index, true)),
                3 => return Some((result.index, false)),
                4 => {
                    assert_ne!(result.index, u32::MAX);
                    self.0.resize(result.index as usize, 0);
                }
                _ => unreachable!(),
            }
        }
    }
}
#[derive(Debug, Default)]
pub(super) struct Timelines {
    sources: Rows,
    bound: Rows,
    scrolls: Rows,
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
        if self
            .timelines
            .sources
            .put(node, x.map(|axis| ((0, 0, axis), [0.; 2])))
            .is_some()
        {
            for i in 0..self.timelines.bound.len() {
                let k::MotionTimelineRow { kind, source, .. } = self.timelines.bound.at(i);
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
        let old = self.timelines.scrolls.get(node).map(|r| [r.a, r.b]);
        let [a, b] = old.unwrap_or_default();
        if k::motion_engine_set_scroll_offset(x, y, old.is_some(), a, b).unwrap() {
            self.timelines
                .scrolls
                .put(node, Some(((1, 0, false), [x, y])));
            for i in 0..self.timelines.bound.len() {
                let k::MotionTimelineRow { kind, source, .. } = self.timelines.bound.at(i);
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
        match self
            .timelines
            .bound
            .put(node, binding.map(|(name, range)| (name.parts(), range)))
        {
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
        for i in 0..self.timelines.bound.len() {
            self.seek_timeline(i);
        }
    }
    pub(super) fn seek_bound(&mut self, node: u64) {
        if let Some(i) = self.timelines.bound.index(node) {
            self.seek_timeline(i);
        }
    }
    fn seek_timeline(&mut self, i: u32) {
        let k::MotionTimelineRow {
            node,
            source,
            kind,
            axis,
            a,
            b,
        } = self.timelines.bound.at(i);
        let drag = self.timelines.sources.get(source).map(|r| r.axis);
        let offset = match kind {
            0 => drag
                .and_then(|_| self.value(source, Property::Translate))
                .map(|v| [v.x, v.y]),
            1 => self.timelines.scrolls.get(source).map(|r| [r.a, r.b]),
            _ => None,
        };
        let horizontal =
            k::motion_timeline_horizontal(kind, drag.unwrap_or_default(), axis).unwrap();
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
