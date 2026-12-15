fn put_voice(row: &mut [u64; 32], v: &Voice) {
    row[9] = v.sound.0;
    row[10] = v.bus.0;
    row[11..17].copy_from_slice(&rows::track_row(v.gain));
    row[17..23].copy_from_slice(&rows::track_row(v.pitch));
}
fn builder(v: Option<Voice>, op: u32, x: u64, values: &[u64]) -> Voice {
    let mut row = [0; 32];
    if let Some(v) = v {
        put_voice(&mut row, &v);
    }
    k::ga_builder(&mut row, true, op, x, values).unwrap();
    Voice {
        sound: SoundId(row[9]),
        bus: BusId(row[10]),
        gain: rows::as_track(&row[11..]),
        pitch: rows::as_track(&row[17..]),
    }
}
impl Voice {
    pub fn new(sound: SoundId) -> Self {
        builder(None, 0, sound.0, &[])
    }
    pub fn bus(self, bus: BusId) -> Self {
        builder(Some(self), 1, bus.0, &[])
    }
    pub fn gain(self, gain: f32) -> Self {
        builder(Some(self), 2, rows::bits(gain), &[])
    }
    pub fn pitch(self, pitch: f32) -> Self {
        builder(Some(self), 3, rows::bits(pitch), &[])
    }
    pub fn gain_track(self, t: Track<f32>) -> Self {
        builder(Some(self), 4, 0, &rows::track_row(t))
    }
    pub fn pitch_track(self, t: Track<f32>) -> Self {
        builder(Some(self), 5, 0, &rows::track_row(t))
    }
}
