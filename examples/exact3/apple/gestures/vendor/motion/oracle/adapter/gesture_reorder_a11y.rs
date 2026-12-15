use super::*;

impl ReorderSession {
    /// Begin keyboard reordering.
    pub fn key_begin(
        &mut self,
        handle_node: u64,
        now_s: f64,
        engine: &mut Engine,
    ) -> Vec<GestureProgramEvent> {
        self.run(11, &[now_s.to_bits(), handle_node], engine)
    }
    /// Navigate to a gap.
    pub fn key_step(
        &mut self,
        dir: ReorderKeyDir,
        now_s: f64,
        engine: &mut Engine,
    ) -> Vec<GestureProgramEvent> {
        self.run(12, &[now_s.to_bits(), dir as u64], engine)
    }
    /// Release the current keyboard selection.
    pub fn key_drop(&mut self, now_s: f64, engine: &mut Engine) -> Vec<GestureProgramEvent> {
        self.run(13, &[now_s.to_bits()], engine)
    }
    /// End keyboard reordering without committing.
    pub fn key_cancel(&mut self, now_s: f64, engine: &mut Engine) -> Vec<GestureProgramEvent> {
        self.run(14, &[now_s.to_bits()], engine)
    }
    /// Query the available actions for one handle.
    pub fn available_actions(&self, handle_node: u64) -> ReorderAvailableActions {
        let mut z = vec![0; 2 + 2 * self.words[2] as usize];
        let n = k::motion_reorder_session_available_actions(
            &self.words,
            &self.text,
            handle_node,
            &mut z,
        )
        .unwrap() as usize;
        ReorderAvailableActions {
            can_move_up: z[0] != 0,
            can_move_down: z[1] != 0,
            target_lists: z[2..n]
                .chunks_exact(2)
                .map(|r| (r[0], self.string(r[1])))
                .collect(),
        }
    }
    /// Perform a screen-reader action.
    pub fn step_action(
        &mut self,
        handle_node: u64,
        action: ReorderStepAction,
        _now_s: f64,
        engine: &mut Engine,
    ) -> Option<GestureProgramEvent> {
        self.run(16, &action_words(handle_node, action), engine)
            .pop()
    }
}
