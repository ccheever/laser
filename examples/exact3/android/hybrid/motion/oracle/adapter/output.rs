    fn hint_values(list: u64, axis: u32, velocity: f64) -> [f64; 3] {
        let mut out = [0; 3];
        assert!(k::ah_gesture_hint(list, axis, velocity.to_bits(), &mut out).unwrap());
        out.map(f64::from_bits)
    }
    fn reorder_command(kind: u32, target: u64) -> Option<ReorderStepAction> {
        match k::ah_gesture_action(kind).unwrap() {
            0 => None,
            1 => Some(ReorderStepAction::MoveUp),
            2 => Some(ReorderStepAction::MoveDown),
            3 => Some(ReorderStepAction::MoveToList(target)),
            _ => unreachable!(),
        }
    }
    fn scroll_axes(raw: u32) -> ScrollAxes {
        match k::ah_gesture_axis(raw).unwrap() {
            0 => ScrollAxes::None,
            1 => ScrollAxes::Horizontal,
            2 => ScrollAxes::Vertical,
            3 => ScrollAxes::Both,
            _ => unreachable!(),
        }
    }
    fn pointer_result(&mut self, events: Option<Vec<GestureProgramEvent>>) -> u32 {
        let present = events.is_some();
        let state = events
            .map(|values| self.record_events(values))
            .unwrap_or_default();
        k::ah_gesture_lifecycle(present, state).unwrap()
    }
    fn reorder_slop(&self) -> f64 {
        let current = self.runtime.platform_feel().map(|f| f.slop);
        f64::from_bits(
            k::ah_gesture_slop(
                current.is_some(),
                current.unwrap_or_default().to_bits(),
                PlatformFeel::android().slop.to_bits(),
            )
            .unwrap(),
        )
    }
    fn lift_ids(origin: u64, list: u64, hidden: Option<u64>, target: u64) -> [i64; 4] {
        let mut ids = [0; 4];
        assert!(k::ah_gesture_lift(
            origin,
            list,
            hidden.is_some(),
            hidden.unwrap_or_default(),
            target,
            &mut ids
        )
        .unwrap());
        ids.map(|id| id as i64)
    }
