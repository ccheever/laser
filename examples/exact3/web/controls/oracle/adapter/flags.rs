impl Hooks {
    fn control_mask(&self) -> u64 {
        let flags = [
            self.selected,
            self.retired_events,
            self.unread,
            self.range,
            self.range_reader,
            self.calendar,
            self.slider_fill,
            self.range_cancel,
            self.select,
            self.text,
            self.text_rows,
            self.other_rows,
            self.fresh_only,
            self.adopt_discrete,
            self.cold_ime,
            self.continuation,
            self.presses,
            self.text_node.is_some(),
            self.textarea,
            self.managed_textarea,
            self.text_writer,
            self.unbound_text,
            self.routed,
            self.editable,
            self.checked,
            self.change,
            self.readers,
            self.click,
            self.general_events,
            self.ordinary,
            !self.gesture_keys.is_empty(),
            self.freeze_gestures,
            self.select_change,
            self.select_default,
            self.input,
            self.development,
            self.removable,
            self.disabled,
            self.inert,
            self.unread_row,
            self.many,
            option_env!("EXACT_CONTROL_AUDIT").is_some(),
        ];
        flags.iter().rev().fold(0, |a, &b| a << 1 | u64::from(b))
    }
    fn control_reader(&self) -> u64 {
        use text::Reader::*;
        match self.reader {
            Some(Single) => 0,
            Some(Multi(i)) => (i as u64) << 8 | 1,
            Some(Either(i)) => (i as u64) << 8 | 2,
            Some(Absent) => 3,
            Some(Mixed) => 4,
            None => 5,
        }
    }
}
