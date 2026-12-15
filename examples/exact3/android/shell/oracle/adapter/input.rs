#[derive(Clone, Debug)]
pub struct PadReservations {
    table: Arc<Vec<u64>>,
}
impl Default for PadReservations {
    fn default() -> Self {
        Self {
            table: Arc::new(vec![0; 2]),
        }
    }
}
impl PadReservations {
    pub fn count(&self) -> usize {
        self.table[1] as usize
    }
    pub fn devices(&self) -> impl Iterator<Item = i32> + '_ {
        self.table[2..]
            .chunks_exact(2)
            .take(self.table[0] as usize)
            .map(|r| r[0] as i32)
    }
    fn request(&mut self, op: u32, device: i32, index: u32, value: u32, spare: usize) -> bool {
        let table = Arc::make_mut(&mut self.table);
        loop {
            match ash::ash_pad(table, op, device, index, value, spare as u64).unwrap() {
                0 => return false,
                1 => return true,
                2 => table.resize(table.len() + 2, 0),
                _ => unreachable!(),
            }
        }
    }
    pub fn admit(&mut self, input: Input, spare: usize) -> bool {
        match input {
            Input::PadButton(s) => self.request(0, s.device, s.button.into(), s.down.into(), spare),
            Input::PadAxis(s) => self.request(1, s.device, s.axis.into(), s.value.to_bits(), spare),
            _ => false,
        }
    }
    pub fn remove(&mut self, device: i32) -> bool {
        self.request(2, device, 0, 0, 0)
    }
}
