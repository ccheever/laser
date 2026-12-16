    fn frame_actions(&self) -> u32 {
        crate::frame_contract::rc_frame_actions(self.frame_hooks).unwrap()
    }
