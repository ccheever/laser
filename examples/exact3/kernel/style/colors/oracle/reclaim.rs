use laser_style as k;
fn id(slot: u16, generation: u8) -> u16 {
    k::ks_wide_id(slot.into(), generation.into()).unwrap() as u16
}
impl Table {
    fn sweep(&mut self) {
        let mut held = WideMark::default();
        for mark in self.holders.values() {
            held.union(mark)
        }
        let batches = self
            .batches
            .values()
            .chain(self.opened.values())
            .copied()
            .collect::<Vec<_>>();
        let stamps = self
            .slots
            .iter()
            .map(|s| s.value.as_ref().map_or(0, |_| s.minted))
            .collect::<Vec<_>>();
        let mut remove = vec![0; stamps.len()];
        let count =
            k::ks_wide_reclaim(self.state[0], &batches, &held.0, &stamps, &mut remove).unwrap();
        assert_eq!(self.event(1, count), 1);
        for &i in &remove[..count as usize] {
            let s = &mut self.slots[i as usize];
            let value = s.value.take().unwrap();
            self.by_text.remove(&value.text);
            s.generation = (s.generation + 1) & 15;
            self.free.push(i as u16);
        }
    }
}
impl WideMark {
    pub fn color(&mut self, c: ColorValue) {
        if let ColorValue::Wide(id) = c {
            self.slot(id)
        }
    }
    pub fn slot(&mut self, id: u16) {
        assert!(k::ks_wide_mark(id.into(), &mut self.0).unwrap())
    }
    pub fn slots(&self) -> Vec<u16> {
        let mut v = vec![0; WIDE_CAP];
        let n = k::ks_wide_slots(&self.0, &mut v).unwrap();
        v[..n as usize].iter().map(|&x| x as u16).collect()
    }
    pub fn union(&mut self, other: &WideMark) {
        assert!(k::ks_wide_union(&other.0, &mut self.0).unwrap())
    }
}
