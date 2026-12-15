#[derive(Clone)]
struct Contacts([u64; 195]);

impl Default for Contacts {
    fn default() -> Self { Self([0; 195]) }
}
impl Contacts {
    fn held(&self) -> u32 { self.0[0] as u32 }
    fn reset(&mut self) {
        assert!(ash::ash_contact_row(&mut self.0, 0, 0, &mut []).unwrap());
    }
    fn removed(&mut self, at_ns: u64) {
        assert!(ash::ash_contact_row(&mut self.0, 1, 0, &mut [at_ns]).unwrap());
    }
    fn read(&mut self, id: usize) -> Option<PointerSample> {
        let mut row = [0; 6];
        ash::ash_contact_row(&mut self.0, 2, id as u32, &mut row).unwrap().then(|| Self::decode(id, row))
    }
    fn decode(id: usize, row: [u64; 6]) -> PointerSample {
        PointerSample {
            id: id as i32,
            phase: [Phase::Down, Phase::Move, Phase::Up, Phase::Cancel][row[0] as usize],
            at_ns: row[1],
            x_px: f32::from_bits(row[2] as u32),
            y_px: f32::from_bits(row[3] as u32),
            density: f32::from_bits(row[4] as u32),
            primary: row[5] != 0,
        }
    }
    fn end(&mut self, id: usize) {
        assert!(ash::ash_contact_row(&mut self.0, 3, id as u32, &mut []).unwrap());
    }
    fn encode(p: PointerSample) -> [u64; 6] {
        [p.phase as u64, p.at_ns, p.x_px.to_bits().into(),
            p.y_px.to_bits().into(), p.density.to_bits().into(), p.primary as u64]
    }
    fn write(&mut self, id: usize, p: PointerSample) {
        let mut row = Self::encode(p);
        assert!(ash::ash_contact_row(&mut self.0, 4, id as u32, &mut row).unwrap());
    }
}
