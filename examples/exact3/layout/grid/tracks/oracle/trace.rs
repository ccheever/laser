fn record(line: String) {
    use std::{collections::BTreeSet, sync::Mutex};
    static SEEN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    if SEEN.lock().unwrap().insert(line.clone()) {
        println!("GD|{line}|");
    }
}

fn emit(kind: &str, words: &[u32]) {
    let mut row = kind.to_owned();
    use std::fmt::Write;
    for v in words {
        write!(row, " {v}").unwrap();
    }
    record(row);
}
fn diagnostic(d: &UnitDiagnostic) -> u32 {
    match d {
        UnitDiagnostic::NanInput => 1,
        UnitDiagnostic::Saturated => 2,
        UnitDiagnostic::NeedsIntrinsicSize => 7,
        _ => panic!(),
    }
}
fn breadth_words(b: Breadth) -> [u32; 4] {
    use Breadth::*;
    match b {
        Fixed(v) => [0, v.raw() as u32, 0, 0],
        Auto => [1, 0, 0, 0],
        MinContent => [2, 0, 0, 0],
        MaxContent => [3, 0, 0, 0],
        Fit(v) => [4, v.raw() as u32, 0, 0],
        Flex(w) => [5, 0, w as u32, (w >> 32) as u32],
    }
}
fn track_words(t: &Track) -> Vec<u32> {
    let mut w = breadth_words(t.min).to_vec();
    w.extend(breadth_words(t.max));
    w.extend([
        t.base.raw() as u32,
        t.limit.is_some() as u32,
        t.limit.unwrap_or_default().raw() as u32,
        u32::try_from(t.growing_limit_group).unwrap(),
    ]);
    w
}
fn trace_spec(t: &GridTrackSize, basis: Option<LayoutUnit>, calc: &CalcTable) {
    let (data, cmp) = calc_data(calc);
    let mut w = vec![
        basis.is_some() as u32,
        basis.unwrap_or_default().raw() as u32,
        cmp as u32,
    ];
    if let GridTrackSize::MinMax(pair) = t {
        w.push(1);
        w.extend(spec_words(&pair.0));
        w.extend(spec_words(&pair.1));
    } else {
        w.push(0);
        w.extend(spec_words(t));
        w.extend([0; 12]);
    }
    match Track::reference_new(0, (1, Some(t)), &[], basis, calc) {
        Ok((tr, cyclic)) => {
            w.extend([0, cyclic as u32]);
            w.extend(track_words(&tr));
        }
        Err(d) => {
            w.push(diagnostic(&d));
            w.extend([0; 13]);
        }
    }
    match reference_counting_breadth(t, basis, calc) {
        Ok(n) => w.extend([0, n as u32]),
        Err(d) => w.extend([diagnostic(&d), 0]),
    }
    w.push(u32::try_from(data.len()).unwrap());
    w.extend(data);
    emit("track", &w);
}
pub(crate) fn counting_breadth(
    t: &GridTrackSize,
    basis: Option<LayoutUnit>,
    calc: &CalcTable,
) -> Result<i64, UnitDiagnostic> {
    trace_spec(t, basis, calc);
    reference_counting_breadth(t, basis, calc)
}
impl Track {
    pub fn new(
        index: i64,
        explicit: (usize, Option<&GridTrackSize>),
        implicit: &[GridTrackSize],
        basis: Option<LayoutUnit>,
        calc: &CalcTable,
    ) -> Result<(Self, bool), UnitDiagnostic> {
        let (count, ex) = explicit;
        let pat: Vec<_> = (0..implicit.len())
            .map(|i| GridTrackSize::Length(LengthValue::Px(i as f32)))
            .collect();
        let marker = Self::reference_new(
            index,
            (count, ex.map(|_| &GridTrackSize::MaxContent)),
            &pat,
            None,
            calc,
        )
        .unwrap()
        .0;
        let offset = match marker.min {
            Breadth::Fixed(v) => (v.raw() / 64) as u32,
            Breadth::MaxContent => u32::MAX,
            _ => u32::MAX - 1,
        };
        emit(
            "select",
            &[
                index as u32,
                (index >> 32) as u32,
                u32::try_from(count).unwrap(),
                ex.is_some() as u32,
                u32::try_from(implicit.len()).unwrap(),
                offset,
            ],
        );
        let t = ex
            .or_else(|| implicit.get(offset as usize))
            .unwrap_or(&GridTrackSize::Auto);
        trace_spec(t, basis, calc);
        Self::reference_new(index, explicit, implicit, basis, calc)
    }
}
impl IntrinsicStage {
    pub fn value(
        self,
        c: Contribution,
        constrained: bool,
        max_content: bool,
        spanning: bool,
        flexible: bool,
    ) -> LayoutUnit {
        let v = self.reference_value(c, constrained, max_content, spanning, flexible);
        emit(
            "value",
            &[
                self as u32,
                c.minimum.raw() as u32,
                c.explicit_minimum.raw() as u32,
                c.min_content.raw() as u32,
                c.max_content.raw() as u32,
                c.fixed_max.is_some() as u32,
                c.fixed_max.unwrap_or_default().raw() as u32,
                constrained as u32,
                max_content as u32,
                spanning as u32,
                flexible as u32,
                v.raw() as u32,
            ],
        );
        v
    }
    fn trace(self, t: &Track, target: LayoutUnit, flexible: bool, proposed: i64, group: usize) {
        let mut w = track_words(t);
        w.extend([
            self as u32,
            target.raw() as u32,
            flexible as u32,
            proposed as u32,
            (proposed >> 32) as u32,
            u32::try_from(group).unwrap(),
        ]);
        let limit = self.reference_single_track_limit(t, target, flexible);
        w.extend([
            self.next().map_or(6, |s| s as u32),
            self.grows_base() as u32,
            self.affected(t, flexible, false) as u32,
            self.affected(t, flexible, true) as u32,
            self.preferred(t.max) as u32,
            self.size(t).raw() as u32,
            limit.is_some() as u32,
            limit.unwrap_or_default() as u32,
        ]);
        let mut tmp = Track { ..*t };
        self.reference_apply_single_track_base(&mut tmp, target, flexible);
        w.push(tmp.base.raw() as u32);
        tmp.base = t.base;
        self.reference_apply(&mut tmp, proposed, group);
        w.extend([
            tmp.base.raw() as u32,
            tmp.limit.is_some() as u32,
            tmp.limit.unwrap_or_default().raw() as u32,
            u32::try_from(tmp.growing_limit_group).unwrap(),
        ]);
        emit("stage", &w);
    }
    pub fn apply_single_track_base(self, t: &mut Track, target: LayoutUnit, flexible: bool) {
        self.trace(t, target, flexible, target.raw() as i64, 0);
        self.reference_apply_single_track_base(t, target, flexible);
    }
    pub fn single_track_limit(self, t: &Track, target: LayoutUnit, flexible: bool) -> Option<i64> {
        self.trace(t, target, flexible, target.raw() as i64, 0);
        self.reference_single_track_limit(t, target, flexible)
    }
    pub fn apply(self, t: &mut Track, proposed: i64, group: usize) {
        self.trace(
            t,
            LayoutUnit::from_raw(proposed as i32),
            false,
            proposed,
            group,
        );
        self.reference_apply(t, proposed, group)
    }
}

impl Spread {
    pub fn step(
        &mut self,
        tracks: &[Track],
        planned: &mut PlannedTracks,
        budget: &mut Budget,
    ) -> bool {
        if self.trace.len() == 7 {
            for t in &tracks[self.first..self.end] {
                self.trace.extend(track_words(t));
            }
            self.trace.push(u32::try_from(planned.vals.len()).unwrap());
            self.trace.push(u32::try_from(planned.dirty.len()).unwrap());
            for &i in &planned.dirty {
                self.trace
                    .extend([u32::try_from(i).unwrap(), planned.vals[i] as u32]);
            }
        }
        let cost = budget.layout_work.grid_limit_tracks;
        let done = self.reference_step(tracks, planned, budget);
        let phase = match self.phase {
            SpreadPhase::Scan => 0,
            SpreadPhase::Prepare => 1,
            SpreadPhase::Distribute => 2,
        };
        self.trace.extend([
            done as u32,
            budget.layout_work.grid_limit_tracks - cost,
            u32::try_from(self.cursor).unwrap(),
            self.space as u32,
            (self.space >> 32) as u32,
            phase,
            self.targets as u32,
            u32::try_from(planned.dirty.len()).unwrap(),
        ]);
        if done {
            for &i in planned.dirty.iter().rev() {
                self.trace
                    .extend([u32::try_from(i).unwrap(), planned.vals[i] as u32]);
            }
            emit("spread", &self.trace);
        }
        done
    }
}
