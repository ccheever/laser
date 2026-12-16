//! Drag, keyboard and accessibility reordering over a K session.
// DECLARATIONS
mod a11y;
mod helpers;
use laser_motion as k;
// ROWS

/// Backing storage for one K reorder session.
#[derive(Debug, Clone)]
pub struct ReorderSession {
    words: Vec<u64>,
    text: Vec<u8>,
}
impl Default for ReorderSession {
    fn default() -> Self {
        Self::new()
    }
}
impl ReorderSession {
    /// Create an empty session.
    pub fn new() -> Self {
        let mut words = vec![0; 64];
        k::motion_reorder_session_new(&mut words).unwrap();
        Self {
            words,
            text: vec![],
        }
    }
    /// Current lifecycle phase.
    pub fn phase(&self) -> ReorderPhase {
        use ReorderPhase::*;
        [Idle, Armed, Dragging, Holding, Settling, KeyActive]
            [k::motion_reorder_session_phase(&self.words).unwrap() as usize]
    }
    /// Whether a gesture owns the session.
    pub fn is_active(&self) -> bool {
        k::motion_reorder_session_is_active(&self.words).unwrap()
    }
    /// Whether the layout includes a reorder list.
    pub fn has_lists(&self) -> bool {
        k::motion_reorder_session_has_lists(&self.words).unwrap()
    }
    /// Time of the next hold timeout.
    pub fn next_deadline(&self) -> Option<f64> {
        let x = k::motion_reorder_session_next_deadline(&self.words).unwrap();
        (x != u64::MAX).then(|| f64::from_bits(x))
    }
    /// Publish a layout snapshot.
    pub fn sync_lists(
        &mut self,
        lists: Vec<ReorderListDesc>,
        handles: Vec<ReorderHandleDesc>,
        engine: &mut Engine,
        now_s: f64,
    ) -> Vec<GestureProgramEvent> {
        let (mut words, mut text) = packet(&lists, &handles, now_s, &snapshot(engine));
        let [n, b, c] = [0, 1, 2]
            .map(|kind| k::motion_reorder_space(kind, &self.words, &words).unwrap() as usize);
        assert!(n >= words.len() && b >= text.len() && c > 0);
        words.resize(n, 0);
        text.resize(b, 0);
        let mut q = vec![0; c];
        assert!(k::motion_reorder_session_sync_lists(
            &self.words,
            &self.text,
            &mut words,
            &mut text,
            &mut q
        )
        .unwrap());
        words.truncate(words[0] as usize);
        text.truncate(words[55] as usize);
        q.truncate(words[6] as usize);
        self.words = words;
        self.text = text;
        self.execute(&q, engine)
    }
    /// Route a pointer in root coordinates.
    #[allow(clippy::too_many_arguments)]
    pub fn step_pointer_root(
        &mut self,
        pointer_id: u32,
        phase: PointerPhase,
        root_x: f64,
        root_y: f64,
        time_s: f64,
        hit_chain: &[u64],
        platform_slop: f64,
        engine: &mut Engine,
    ) -> (bool, Vec<GestureProgramEvent>) {
        let v = ptr(
            pointer_id,
            phase,
            root_x,
            root_y,
            time_s,
            hit_chain,
            platform_slop,
        );
        let events = self.run(1, &v, engine);
        (self.words[7] != 0, events)
    }
    /// Run the requested frame before reporting the updated overlay to K.
    pub fn advance(&mut self, now_s: f64, engine: &mut Engine) -> Vec<GestureProgramEvent> {
        let v = [now_s.to_bits()];
        let mut events = self.run(2, &v, engine);
        events.extend(self.run(3, &v, engine));
        events
    }
    /// Live autoscroll direction and rate.
    pub fn autoscroll_hint(&self) -> Option<AutoScrollHint> {
        let v = self.view(&[0; 21]);
        (v[4] != 0).then(|| AutoScrollHint {
            list_node: v[5],
            axis: 1,
            velocity_dp_s: f64::from_bits(v[6]),
        })
    }
    /// Refresh the ports requested by K.
    pub fn refresh_viewports(
        &mut self,
        mut measure: impl FnMut(u64) -> Option<ReorderViewport>,
        input_handle: Option<u64>,
        now_s: f64,
        engine: &mut Engine,
    ) -> Option<Vec<GestureProgramEvent>> {
        let mut v = vec![
            now_s.to_bits(),
            input_handle.is_some() as u64,
            input_handle.unwrap_or_default(),
        ];
        for q in self.requests(4, &v, &snapshot(engine)).chunks_exact(8) {
            assert_eq!(q[0], 11);
            v.extend(measure(q[1]).as_ref().map(viewport).unwrap_or([0; 9]));
        }
        let events = self.run(5, &v, engine);
        (self.words[7] != 0).then_some(events)
    }
    /// Feed back the armed row's live rect.
    pub fn measure_armed_row(
        &mut self,
        measure: impl FnOnce(u64) -> Option<ReorderViewport>,
    ) -> bool {
        let q = self.requests(6, &[0], &[0; 21]);
        let answer = q.chunks_exact(8).next().and_then(|r| measure(r[1]));
        let mut v = vec![0, answer.is_some() as u64];
        if let Some(p) = answer {
            v.extend(&viewport(&p)[2..6]);
        }
        self.requests(7, &v, &[0; 21]);
        self.words[7] != 0
    }
    /// Refresh the scrolled offset.
    pub fn step_scroll(
        &mut self,
        list_node: u64,
        new_scroll_y: f64,
        now_s: f64,
        engine: &mut Engine,
    ) -> Vec<GestureProgramEvent> {
        self.run(
            8,
            &[now_s.to_bits(), list_node, new_scroll_y.to_bits()],
            engine,
        )
    }
    /// Notify K of a refused hold.
    pub fn reject_hold(&mut self, now_s: f64, engine: &mut Engine) -> Vec<GestureProgramEvent> {
        self.run(9, &[now_s.to_bits()], engine)
    }
    /// Cancel a reorder.
    pub fn cancel(&mut self, now_s: f64, engine: &mut Engine) -> Vec<GestureProgramEvent> {
        self.run(10, &[now_s.to_bits()], engine)
    }
    /// Current overlay.
    pub fn lifted_visual(&self, engine: &Engine) -> Option<LiftedVisual> {
        let v = self.view(&snapshot(engine));
        let f = |i: usize| f64::from_bits(v[i]);
        (v[7] != 0).then(|| LiftedVisual {
            origin_row_node: v[8],
            origin_list_node: v[9],
            item_key: self.string(v[10]),
            origin_rect: [f(11), f(12), f(13), f(14)],
            dx: f(15),
            dy: f(16),
            scale: f(17),
            elevation: f(18),
            opacity: f(19),
            hidden_row_node: (v[20] != 0).then_some(v[21]),
            target_list_node: v[22],
            target_before_key: self.optional(v[23]),
            settling: v[24] != 0,
        })
    }
    /// Presentation offset of a mounted sibling.
    pub fn sibling_offset(&self, row_node: u64, engine: &Engine) -> f64 {
        let val = engine.value(REORDER_OFFSET_NODE_BIT | row_node, Property::Translate);
        k::motion_reorder_session_sibling_offset(&self.words, row_node, val.map_or(0., |v| v.y))
            .unwrap()
    }
    /// Mounted synthetic siblings.
    pub fn active_sibling_nodes(&self) -> Vec<u64> {
        self.view(&[0; 21]).split_off(26)
    }
    /// Whether the overlay hides this row.
    pub fn is_row_hidden(&self, row_node: u64, engine: &Engine) -> bool {
        k::motion_reorder_session_is_row_hidden(&self.view(&snapshot(engine)), row_node).unwrap()
    }
}
