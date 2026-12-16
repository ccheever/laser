// The generated record travels with a kept view, independent of the
// receiving view's anchor identity and of any live overlay publication.
#[derive(Default)]
struct ViewsSlot(crate::kv::GcRigSlot);
impl Clone for ViewsSlot {
    fn clone(&self) -> Self {
        let mut dst = Self::default();
        assert!(crate::kv::gc_rigslot_copy(&self.0, &mut dst.0).unwrap());
        dst
    }
}
impl Drop for ViewsSlot {
    fn drop(&mut self) {
        let released = crate::kv::gc_rigslot_release(&mut self.0);
        if !std::thread::panicking() {
            assert!(released.unwrap());
        }
    }
}

impl KeptView {
    fn closed_shot(
        &mut self,
        at: &RigTick,
        scale: f32,
        revision: u64,
        anchor: u64,
    ) -> Option<Shot> {
        let slot = &mut self.slot.0;
        let (kind, position, steps) = crate::views_word::closed::project(self.rig.as_mut()?.any())?;
        assert!(crate::kv::gc_rigslot_edit(slot, kind, position.to_bits()).unwrap());
        let s = at.settings;
        let settings = u32::from(s.reduced_motion)
            | u32::from(s.increased_contrast) << 1
            | u32::from(s.dark) << 2;
        #[cfg(debug_assertions)]
        let settings = settings | u32::from(s.prove_present) << 3 | u32::from(s.prove_scratch) << 4;
        let key = crate::kv::GcRigKey {
            width: at.size.width.to_bits(),
            height: at.size.height.to_bits(),
            x: at.safe.x.to_bits(),
            y: at.safe.y.to_bits(),
            safe_width: at.safe.width.to_bits(),
            safe_height: at.safe.height.to_bits(),
            scale: scale.to_bits(),
            revision,
            settings,
            anchor,
        };
        let old_tick = slot.shot.ready.then_some(slot.tick);
        let result = crate::kv::gc_rigslot_shot(slot, at.tick.0, &key).unwrap();
        if !result.ready {
            return None;
        }
        if old_tick != Some(slot.tick) {
            if let Some(counter) = steps {
                counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }
        *position = f32::from_bits(slot.position);
        let project = |shot: crate::kv::GcRigOutput| {
            let mut pose = Pose::IDENTITY;
            pose.translation.x = f32::from_bits(shot.camera.x);
            Shot::new(
                Camera::new(pose, Lens::orthographic(f32::from_bits(shot.camera.size))),
                shot.cut,
                shot.moving,
            )
        };
        self.shot = Some(project(slot.shot));
        self.clock.cut |= slot.cut;
        slot.cut = false;
        Some(project(result))
    }
}
