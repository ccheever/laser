struct Fields(Vec<f32>, Vec<u8>);
impl Fields {
    fn new<T: Lerp>(v: T) -> Self {
        let mut f = Self(Vec::new(), Vec::new());
        v.__lend(&mut f.0, &mut f.1);
        f
    }
    fn take<T: Lerp>(self, mut value: T) -> T {
        value.__take(&mut self.0.into_iter(), &mut self.1.into_iter());
        value
    }
}
fn registered_finite<T: Lerp>(v: T) -> bool {
    let (kind, n) = T::__LAYOUT.unwrap();
    let f = Fields::new(v);
    crate::gc::gc_looks_finite(kind, n.try_into().unwrap(), &f.0, &f.1).unwrap()
}
macro_rules! registered {
    ($($t:ty),*) => { $(impl TrackValue for $t {
        fn is_finite(self)->bool {registered_finite(self)}
    })* };
}
registered!(f32, u8, Vec2, Vec3, Quat, Pose);
impl<T: TrackValue, const N: usize> TrackValue for [T; N] {
    fn is_finite(self) -> bool {
        if Self::__LAYOUT.is_some() {
            registered_finite(self)
        } else {
            self.into_iter().all(TrackValue::is_finite)
        }
    }
}
impl<T: Lerp> Track<T> {
    fn spec(&self) -> Option<crate::gc::GcTrackSpec> {
        let (kind, n) = T::__LAYOUT?;
        Some(crate::gc::GcTrackSpec {
            kind,
            count: n.try_into().unwrap(),
            start: self.start.0,
            bits: self.phase.bits().into(),
            ticks: self.ticks,
            curve: self.curve as u32,
        })
    }
    fn sample_fields(
        &self,
        spec: crate::gc::GcTrackSpec,
        tick: Tick,
        phase: f32,
        precise: bool,
    ) -> Option<T> {
        let mut a = Fields::new(self.value);
        let b = Fields::new(self.target);
        if !crate::gc::gc_looks_typed_sample(
            &spec, tick.0, phase, precise, &mut a.0, &b.0, &mut a.1, &b.1,
        )
        .unwrap()
        {
            if cfg!(debug_assertions) {
                panic!("attempt to add with overflow");
            }
            return None;
        }
        Some(a.take(self.value))
    }
    fn splice_fields(
        &self,
        mut spec: crate::gc::GcTrackSpec,
        now: Tick,
        phase: Phase,
        target: T,
        ticks: u32,
    ) -> Self {
        let mut a = Fields::new(self.value);
        let mut b = Fields::new(self.target);
        let c = Fields::new(target);
        match crate::gc::gc_looks_splice(
            &mut spec,
            now.0,
            phase.bits().into(),
            ticks,
            &mut a.0,
            &mut b.0,
            &c.0,
            &mut a.1,
            &mut b.1,
            &c.1,
        )
        .unwrap()
        {
            0 => Self {
                value: a.take(self.value),
                target: b.take(self.target),
                start: Tick(spec.start),
                phase: Phase::from_bits(spec.bits.try_into().unwrap()),
                ticks: spec.ticks,
                curve: self.curve,
            },
            1 => panic!("a track retarget needs at least one tick; pass a positive duration"),
            2 => panic!("a track retarget needs a finite target; pass a value with finite fields"),
            _ => unreachable!(),
        }
    }
}
