    fn frame_actions(&self) -> u32 {
        use crate::frame_contract as c;
        let mut policy = c::RcPassHooks::default();
        if let Some((_, hooks)) = self.post {
            c::rc_post_install(&mut policy, hooks.filter.is_some(), hooks.scheduled.is_some()).unwrap();
        }
        c::rc_post_actions(policy).unwrap()
    }

