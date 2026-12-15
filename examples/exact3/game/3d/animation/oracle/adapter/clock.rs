use g3_native as k;

// The clip provider lends immutable rows. Equal playback values have
// the same local index. K chooses which row survives each transition.
impl ClockPair {
    fn row(&self) -> k::G3ClockPair {
        k::G3ClockPair {
            current: 0,
            previous: u32::from(self.previous.is_some_and(|p| p != self.current)),
            has_previous: self.previous.is_some() as _,
            tick: self.tick.0,
        }
    }
    fn flags(&self, tick: Tick) -> u32 {
        k::g3_clock_pair_flags(
            &self.row(),
            self.current.moving(),
            self.previous.is_some_and(|p| p.moving()),
            tick.0,
        )
        .unwrap()
    }
    fn bind(row: k::G3ClockPair, rows: [FrameClips; 3]) -> Self {
        Self {
            current: rows[row.current as usize],
            previous: (row.has_previous != 0).then(|| rows[row.previous as usize]),
            tick: Tick(row.tick),
        }
    }
    pub fn new(current: FrameClips, tick: Tick) -> Self {
        Self::bind(k::g3_clock_pair_new(0, tick.0).unwrap(), [current; 3])
    }
    pub fn set(&mut self, current: FrameClips, tick: Tick, restart: bool) {
        let v = k::g3_clock_pair_set(&self.row(), 2, tick.0, restart).unwrap();
        *self = Self::bind(
            v,
            [self.current, self.previous.unwrap_or(self.current), current],
        );
    }
    pub fn states(&self) -> [FrameClips; 2] {
        [self.at(0.0).0, self.at(1.0).0]
    }
    pub fn turn(&mut self, tick: Tick) -> bool {
        let flags = self.flags(tick);
        let v = k::g3_clock_pair_turn(&self.row(), tick.0).unwrap();
        *self = Self::bind(
            v,
            [
                self.current,
                self.previous.unwrap_or(self.current),
                self.current,
            ],
        );
        flags & 4 != 0
    }
    pub(super) fn sample_flags(&self) -> u32 {
        self.flags(self.tick)
    }
    pub fn active(&self) -> bool {
        self.flags(self.tick) & 1 != 0
    }
    pub fn at(&self, phase: f32) -> (FrameClips, f32, usize) {
        let q = k::g3_clock_pair_at(&self.row(), phase.to_bits()).unwrap();
        (
            [self.current, self.previous.unwrap_or(self.current)][q.completed as usize],
            f32::from_bits(q.remaining as u32),
            q.detail as usize,
        )
    }
    pub fn moving(&self) -> bool {
        self.flags(self.tick) & 2 != 0
    }
    pub fn phase_key(&self, phase: f32) -> u32 {
        k::g3_clock_pair_key(self.flags(self.tick), phase.to_bits()).unwrap()
    }
}
