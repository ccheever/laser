        use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

        let read = self.store.revision();
        assert!(crate::gc::gc_world_begin_pose(&mut self.posed, read.0).unwrap());
        let since = Revision(self.posed.published);
        let result = catch_unwind(AssertUnwindSafe(|| hier::propagate(self, since)));
        assert!(crate::gc::gc_world_finish_pose(&mut self.posed, result.is_ok()).unwrap());
        if let Err(payload) = result {
            resume_unwind(payload);
        }
    }

    pub(crate) fn adopt_poses(&mut self) {
        let read = self.store.revision();
        assert!(crate::gc::gc_world_adopt_pose(&mut self.posed, read.0).unwrap());
