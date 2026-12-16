
impl Clone for Choice {
    fn clone(&self) -> Self {
        let mut a = vec![0; self.value.len()];
        let mut b = vec![0; self.label.len()];
        let pair = laser_style::ks_control_choice_copy(
            self.view, self.disabled, self.value.as_bytes(), self.label.as_bytes(), &mut a, &mut b,
        ).unwrap();
        let mut strings = [Some(a), Some(b)];
        let mut take = |index: u32| String::from_utf8(strings[index as usize].take().unwrap()).unwrap();
        Choice {
            view: pair.view,
            value: take(pair.value),
            label: take(pair.label),
            disabled: pair.disabled != 0,
        }
    }
}
