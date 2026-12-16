use crate::{abi, fields::*, store::host::Session, Tick};
use exact_game_core::{math::Pose, Owner};
#[cfg(all(test, debug_assertions))]
#[path = "../tests/history_seeds/mod.rs"]
mod tests;

/// A sample or fill; a fill remembers the later sample that justified it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entry {
    pub tick: Tick,
    pub source: Tick,
    pub pose: Pose,
    pub density: u32,
    pub sample: bool,
    pub broke: bool,
}
impl Entry {
    pub fn payload(&self) -> [u8; 64] {
        let mut bytes = [0; 64];
        assert!(abi::fx_entry_payload(
            self.tick.0,
            self.source.0,
            &pose(self.pose),
            self.density,
            self.sample,
            self.broke,
            &mut bytes
        )
        .unwrap());
        bytes
    }
}
fn entry(w: &[u32]) -> Option<Entry> {
    (w[15] != 0).then(|| Entry {
        tick: Tick(pair(w, 0)),
        source: Tick(pair(w, 2)),
        pose: place(&w[4..]),
        density: w[14],
        sample: w[15] & 1 != 0,
        broke: w[15] & 2 != 0,
    })
}
/// Whether the retained history answered a restore, or needs a new base sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restored {
    Retained,
    Reset,
}
/// One generation's budget request. Rejected rows remain in the sorted slice for reporting.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub owner: Owner,
    pub part: u16,
    pub slots: u32,
    pub rings: u32,
}
pub fn admit(rows: &mut [Candidate], slots: u32, rings: u32) -> Vec<bool> {
    let mut keys = Vec::new();
    let mut data = Vec::new();
    for row in rows.iter() {
        let (a, b, k) = owner(&row.owner);
        data.extend([
            matches!(row.owner, Owner::Instance { .. }) as u32,
            a,
            b,
            u32::try_from(keys.len()).expect("FX span exceeds u32"),
            u32::try_from(k.len()).expect("FX span exceeds u32"),
            row.part.into(),
            row.slots,
            row.rings,
        ]);
        keys.extend_from_slice(k);
    }
    let mut order = vec![0; rows.len()];
    let count = abi::fx_admission(&data, &keys, slots, rings, &mut order).unwrap() as usize;
    let input = rows.to_vec();
    for (r, i) in rows.iter_mut().zip(order) {
        *r = input[i as usize].clone();
    }
    (0..rows.len()).map(|i| i < count).collect()
}

// The owner holds the writable state. The image backs shared Rust borrows.
struct History {
    session: Session,
    w: Vec<u32>,
}
impl std::fmt::Debug for History {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.w.fmt(f)
    }
}
impl Clone for History {
    fn clone(&self) -> Self {
        let mut h = Self::new(
            u64::from(self.w[1]),
            u16::try_from(self.w[2]).unwrap(),
            self.w[12],
            f32::from_bits(self.w[13]),
        );
        h.w.copy_from_slice(&self.w);
        h.publish_clone();
        h
    }
}
impl History {
    fn new(life: u64, depth: u16, points: u32, spacing: f32) -> Self {
        let size = abi::fx_words(life, depth.into(), points, spacing).unwrap();
        assert_ne!(size, 0, "invalid FX history");
        let mut w = vec![0; size as usize];
        let mut session = Session::new(1).unwrap();
        session.create(0).unwrap();
        assert!(session
            .create_history(0, life, depth.into(), points, spacing.to_bits(), &mut w)
            .unwrap());
        Self { session, w }
    }
    fn publish_clone(&mut self) {
        assert!(self.session.copy_history(0, &self.w).unwrap());
    }
    fn change(
        &mut self,
        op: u32,
        tick: Tick,
        density: u32,
        broke: bool,
        src: &[u32],
    ) -> (bool, [u32; 18]) {
        let mut dst = [0; 18];
        let ok = self
            .session
            .change(0, op, tick.0, density, broke, src, &mut dst, &mut self.w)
            .unwrap();
        (ok, dst)
    }
    fn payload(&self) -> Vec<[u8; 48]> {
        let mut dst = vec![[0; 48]; abi::fx_records(&self.w).unwrap() as usize];
        assert!(abi::fx_pack(&self.w, dst.as_flattened_mut()).unwrap());
        dst
    }
    fn at(&self, i: u32) -> Option<Entry> {
        let p = abi::fx_at(&self.w, i).unwrap() as usize;
        entry(&self.w[p..])
    }
    fn restore(&mut self, t: Option<Tick>) -> Restored {
        if self
            .change(
                if t.is_some() { 2 } else { 3 },
                t.unwrap_or(Tick(0)),
                0,
                false,
                &[],
            )
            .0
        {
            Restored::Retained
        } else {
            Restored::Reset
        }
    }
}
#[derive(Clone, Debug)]
pub struct Ring {
    h: History,
    entries: Vec<Option<Entry>>,
    base: Option<Entry>,
    #[cfg(test)]
    samples: Vec<Option<Tick>>,
    #[cfg(debug_assertions)]
    visits: u64,
}
impl Ring {
    pub fn new(life: u32) -> Self {
        Self::with_depth(life, crate::Build::default().restore_depth)
    }
    pub fn with_depth(life: u32, depth: u16) -> Self {
        assert_ne!(
            abi::fx_words(life.into(), depth.into(), 0, 0.).unwrap(),
            0,
            "ring life must be at most 3600 ticks"
        );
        let h = History::new(life.into(), depth, 0, 0.);
        let n = h.w[0] as usize;
        Self {
            h,
            entries: vec![None; n],
            base: None,
            #[cfg(test)]
            samples: vec![None; n],
            #[cfg(debug_assertions)]
            visits: 0,
        }
    }
    pub fn capacity(&self) -> usize {
        self.entries.len()
    }
    pub fn earliest_restore(&self) -> Tick {
        Tick(pair(&self.h.w, 4))
    }
    pub fn base(&self) -> Option<&Entry> {
        self.base.as_ref()
    }
    pub fn payload(&self) -> Vec<[u8; 48]> {
        self.h.payload()
    }
    pub(crate) fn image(&self) -> &[u32] {
        &self.h.w
    }
    pub fn entry(&self, t: Tick) -> Option<&Entry> {
        let p = abi::fx_entry(&self.h.w, t.0).unwrap();
        if p == 0 {
            None
        } else {
            self.entries[((p - 48) / 16) as usize].as_ref()
        }
    }
    // Private fault-injection tests edit these views directly. Send their
    // mutations through the same snapshot import used for cloning.
    #[cfg(test)]
    fn import(&mut self) {
        let n = self.capacity();
        self.h.w[0] = u32::try_from(n).unwrap();
        for (i, t) in self.samples.iter().take(n).enumerate() {
            let p = 48 + n * 16 + i * 3;
            let tick = t.unwrap_or(Tick(0)).0;
            self.h.w[p..p + 3].copy_from_slice(&[
                tick as u32,
                (tick >> 32) as u32,
                t.is_some() as u32,
            ]);
        }
        let bytes = self.base.map_or([0; 64], |e| e.payload());
        for (i, c) in bytes.chunks_exact(4).enumerate() {
            self.h.w[16 + i] = u32::from_le_bytes(c.try_into().unwrap());
        }
        self.h.publish_clone();
    }
    fn change(
        &mut self,
        op: u32,
        tick: Tick,
        density: u32,
        broke: bool,
        src: &[u32],
    ) -> (bool, [u32; 18]) {
        #[cfg(test)]
        self.import();
        let before = pair(&self.h.w, 6);
        let r = self.h.change(op, tick, density, broke, src);
        self.base = self.h.at(0);
        #[cfg(debug_assertions)]
        {
            self.visits = pair(&self.h.w, 8);
        }
        #[cfg(test)]
        {
            let n = self.capacity();
            for (i, t) in self.samples.iter_mut().take(n).enumerate() {
                let p = 48 + n * 16 + i * 3;
                *t = (self.h.w[p + 2] != 0).then(|| Tick(pair(&self.h.w, p)));
            }
        }
        if before != pair(&self.h.w, 6) || op == 2 || op == 3 {
            for (i, e) in self.entries.iter_mut().enumerate() {
                *e = self.h.at(u32::try_from(i).unwrap() + 1);
            }
        }
        r
    }
    pub fn sample(&mut self, tick: Tick, _previous: Tick, p: Pose, density: u32, broke: bool) {
        self.change(0, tick, density, broke, &pose(p));
    }
    pub fn sample_density(&mut self, tick: Tick, density: u32) {
        self.change(1, tick, density, false, &[]);
    }
    pub fn restore(&mut self, t: Option<Tick>) -> Restored {
        if self
            .change(
                if t.is_some() { 2 } else { 3 },
                t.unwrap_or(Tick(0)),
                0,
                false,
                &[],
            )
            .0
        {
            Restored::Retained
        } else {
            Restored::Reset
        }
    }
    pub fn birth(&self, t: Tick, phase: u8, p: Pose, density: u32) -> (Pose, u32) {
        let mut dst = [0; 16];
        assert!(abi::fx_query(&self.h.w, t.0, phase.into(), density, &pose(p), &mut dst).unwrap());
        (place(&dst[4..]), dst[14])
    }
    #[cfg(debug_assertions)]
    pub fn writes(&self) -> u64 {
        pair(&self.h.w, 6)
    }
    #[cfg(debug_assertions)]
    pub fn visits(&self) -> u64 {
        self.visits
    }
    #[cfg(debug_assertions)]
    pub fn markers(&self) -> u64 {
        pair(&self.h.w, 10)
    }
    #[cfg(debug_assertions)]
    pub fn reset_work(&mut self) {
        self.change(4, Tick(0), 0, false, &[]);
    }
    #[cfg(test)]
    fn latest(&mut self, t: Tick) -> Option<(Entry, Tick)> {
        let (_, v) = self.change(5, t, 0, false, &[]);
        Some((entry(&v)?, Tick(pair(&v, 16))))
    }
    #[cfg(test)]
    fn write(&mut self, e: Entry) {
        let w: Vec<_> = e
            .payload()
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
            .collect();
        self.change(6, e.tick, 0, false, &w);
    }
}

#[derive(Clone, Debug)]
pub struct TrailPoints {
    h: History,
    base: Option<Entry>,
    view: Vec<Entry>,
}
impl TrailPoints {
    pub fn new(t: crate::TrailEffect) -> Self {
        Self::with_depth(t, crate::Build::default().restore_depth)
    }
    pub fn with_depth(t: crate::TrailEffect, depth: u16) -> Self {
        let life = abi::fx_trail_life(t.style.life).unwrap();
        assert!(
            abi::fx_trail_valid(t.points, t.spacing).unwrap(),
            "use a trail from a validated table"
        );
        Self {
            h: History::new(life, depth, t.points, t.spacing),
            base: None,
            view: Vec::with_capacity(t.points as usize),
        }
    }
    fn refresh(&mut self) {
        self.base = self.h.at(0);
        self.view.clear();
        for i in 0..abi::fx_visible(&self.h.w).unwrap() {
            self.view.push(self.h.at(i + 1).unwrap());
        }
    }
    pub fn sample(&mut self, tick: Tick, p: Pose, broke: bool) -> bool {
        let ok = self.h.change(0, tick, 0, broke, &pose(p)).0;
        self.refresh();
        ok
    }
    pub fn points(&self) -> impl DoubleEndedIterator<Item = &Entry> {
        self.view.iter()
    }
    pub fn payload(&self) -> Vec<[u8; 48]> {
        self.h.payload()
    }
    pub fn earliest_restore(&self) -> Tick {
        Tick(pair(&self.h.w, 4))
    }
    pub fn base(&self) -> Option<&Entry> {
        self.base.as_ref()
    }
    pub fn restore(&mut self, t: Option<Tick>) -> Restored {
        let r = self.h.restore(t);
        self.refresh();
        r
    }
    pub fn deadline(&self) -> Option<Tick> {
        if !abi::fx_deadline_valid(&self.h.w).unwrap() {
            // Let rustc apply this build's overflow setting to the same
            // failing addition as the original. Only unchecked builds return.
            let _ = std::hint::black_box(u64::MAX) + 1;
            return Some(Tick(abi::fx_wrapped_tick(&self.h.w).unwrap()));
        }
        let t = abi::fx_last_tick(&self.h.w).unwrap();
        (t != 0).then_some(Tick(t))
    }
}
