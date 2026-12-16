fn beat_after(nominal: f64, period: f64, cutoff: f64) -> f64 {
    f64::from_bits(
        crate::k::cd_beat_after(nominal.to_bits(), period.to_bits(), cutoff.to_bits()).unwrap(),
    )
}
fn words(e: &Entry) -> [u64; 6] {
    [
        e.period.to_bits(),
        e.next_ms.to_bits(),
        e.seq,
        e.marker.unwrap_or(f64::INFINITY).to_bits(),
        0,
        u64::from(e.marker.is_some()),
    ]
}
pub(super) fn from_module(plan: &Plan, resource: usize, ty: TypesId, sub: &str) -> Option<Entry> {
    let (types, fields, names) = super::cd_tables(plan);
    let mut w = [0; 6];
    let dst = crate::cd_output(|dst| Some(crate::k::cd_poll_event(
        0,
        sub.as_bytes(),
        0,
        ty.0,
        &mut w,
        0,
        0,
        0,
        false,
        &types,
        &fields,
        &names,
        dst,
    ).unwrap()))?;
    let value = Value::from_bytes(&dst).ok()?;
    Some(Entry {
        resource,
        ty,
        period: f64::from_bits(w[0]),
        next_ms: f64::from_bits(w[1]),
        seq: w[2],
        marker: (w[5]!=0).then(|| f64::from_bits(w[3])),
        value,
    })
}
impl Samples {
    pub fn value(&self, resource: usize) -> Option<&Value> {
        let keys: Vec<_> = self
            .entries
            .iter()
            .map(|e| e.resource as u64)
            .collect();
        let i = crate::k::cd_poll_find(&keys, resource as u64).unwrap();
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
        // Let the caller's overflow setting govern the panic, before
        // any mutation. Only an unchecked build reaches the wrapping step.
        let action=if e.seq==u64::MAX {
            let _=e.seq+1;
            3
        } else {1};
        let dst = crate::cd_output(|dst| {let n = crate::k::cd_poll_event(
            action,
            &[],
            0,
            e.ty.0,
            &mut w,
            now_ms.to_bits(),
            nominal.to_bits(),
            cutoff.to_bits(),
            live,
            &types,
            &fields,
            &names,
            dst,
        )
        .unwrap();
        assert_ne!(n, u32::MAX, "poll sequence overflow");
        Some(n)});
        e.seq = w[2];
        e.next_ms = f64::from_bits(w[1]);
        e.value = Value::from_bytes(&dst?).ok()?;
        Some(e.resource)
    }
    pub fn reschedule_live(&mut self, index: usize, nominal: f64, done: f64, cutoff: f64) {
        if let Some(e) = self.entries.get_mut(index) {
            let mut w = words(e);
            assert_eq!(
                crate::k::cd_poll_event(
                    2,
                    &[],
                    0,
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
