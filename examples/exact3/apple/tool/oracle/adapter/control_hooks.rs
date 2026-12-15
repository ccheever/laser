use super::SwiftHooks;
use crate::at_bridge as k;

impl SwiftHooks {
    pub(super) fn emit_textarea_type(&self, out: &mut String) {
        k::append(out, |dst| k::at_emit_textarea_type(self.growing_textarea, 0, dst))
    }

    pub(super) fn emit_control_hooks(&self, out: &mut String) {
        k::append(out, |dst| {
            k::at_emit_control_hooks(
                self.select_control,
                self.captured_shown,
                self.canvas_field_events,
                self.date_picker,
                0,
                dst,
            )
        })
    }
}
