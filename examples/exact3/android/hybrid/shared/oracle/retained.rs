impl Rows {
    pub fn replace(&mut self, id: u32, value: &[u32]) -> bool {
        loop {
            let need = k::ah_retained_update(&mut self.dir, &mut self.data, id, value).unwrap();
            match need {
                0 => return false,
                1 => return true,
                u64::MAX => unreachable!(),
                _ => {
                    self.dir
                        .resize(self.dir.len().max((need >> 32) as usize), 0);
                    self.data
                        .resize(self.data.len().max(need as u32 as usize), 0);
                }
            }
        }
    }
}
