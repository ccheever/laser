fn beat_after(nominal: f64, period: f64, cutoff: f64) -> f64 {
    f64::from_bits(
        crate::k::cd_beat_after(nominal.to_bits(), period.to_bits(), cutoff.to_bits()).unwrap(),
    )
}
fn words(e: &Entry) -> [u64; 5] {
    [
        e.period.to_bits(),
        e.next_ms.to_bits(),
        e.seq,
        e.marker.unwrap_or(f64::INFINITY).to_bits(),
        0,
    ]
}
pub(super) fn from_module(plan: &Plan, resource: usize, ty: TypesId, sub: &str) -> Option<Entry> {
    let (types, fields, names) = super::cd_tables(plan);
    let mut w = [0; 5];
    let mut dst = vec![0; exact_plan::bytecode::MAX_VALUE_BYTES as usize];
    let n = crate::k::cd_poll_event(
        0,
        sub.as_bytes(),
        resource.try_into().ok()?,
        ty.0,
        &mut w,
        0,
        0,
        0,
        false,
        &types,
        &fields,
        &names,
        &mut dst,
    )
    .unwrap();
    let value = Value::from_bytes(&dst[..n as usize]).ok()?;
    Some(Entry {
        resource,
        ty,
        period: f64::from_bits(w[0]),
        next_ms: f64::from_bits(w[1]),
        seq: w[2],
        marker: (w[3] != f64::INFINITY.to_bits()).then(|| f64::from_bits(w[3])),
        value,
    })
}
impl Samples {
    pub fn value(&self, resource: usize) -> Option<&Value> {
        let keys: Vec<_> = self
            .entries
            .iter()
            .map(|e| u32::try_from(e.resource).unwrap())
            .collect();
        let i = crate::k::cd_poll_find(&keys, resource.try_into().ok()?).unwrap();
        self.entries.get(i as usize).map(|e| &e.value)
    }
    pub fn due(&self) -> Option<(f64, Due)> {
        let times: Vec<_> = self.entries.iter().map(|e| e.next_ms.to_bits()).collect();
        let i = crate::k::cd_poll_next(&times).unwrap() as usize;
        Some((self.entries.get(i)?.next_ms, Due::Poll(i)))
    }
    pub fn step(
        &mut self,
        index: usize,
        plan: &Plan,
        now_ms: f64,
        nominal: f64,
        live: bool,
        cutoff: f64,
    ) -> Option<usize> {
        let e = self.entries.get_mut(index)?;
        let mut w = words(e);
        let (types, fields, names) = super::cd_tables(plan);
        let mut dst = vec![0; exact_plan::bytecode::MAX_VALUE_BYTES as usize];
        let n = crate::k::cd_poll_event(
            1,
            &[],
            e.resource.try_into().ok()?,
            e.ty.0,
            &mut w,
            now_ms.to_bits(),
            nominal.to_bits(),
            cutoff.to_bits(),
            live,
            &types,
            &fields,
            &names,
            &mut dst,
        )
        .unwrap();
        assert_ne!(n, u32::MAX, "poll sequence overflow");
        e.seq = w[2];
        e.next_ms = f64::from_bits(w[1]);
        e.value = Value::from_bytes(&dst[..n as usize]).ok()?;
        Some(e.resource)
    }
    pub fn reschedule_live(&mut self, index: usize, nominal: f64, done: f64, cutoff: f64) {
        if let Some(e) = self.entries.get_mut(index) {
            let mut w = words(e);
            assert_eq!(
                crate::k::cd_poll_event(
                    2,
                    &[],
                    e.resource.try_into().unwrap(),
                    e.ty.0,
                    &mut w,
                    done.to_bits(),
                    nominal.to_bits(),
                    cutoff.to_bits(),
                    true,
                    &[],
                    &[],
                    &[],
                    &mut []
                )
                .unwrap(),
                1
            );
            e.next_ms = f64::from_bits(w[1]);
        }
    }
}
