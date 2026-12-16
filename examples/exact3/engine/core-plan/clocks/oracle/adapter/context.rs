impl PartialEq for TimeContext {
    fn eq(&self, rhs: &Self) -> bool {
        let compact = |ctx: &Self| {
            context(
                false,
                ctx.epoch_at_zero,
                ctx.utc_offset,
                &ctx.locale,
                &ctx.time_zone,
            )
        };
        if !streamed(&self.locale, &self.time_zone) && !streamed(&rhs.locale, &rhs.time_zone) {
            let (a, left) = compact(self);
            let (b, right) = compact(rhs);
            return k::cp_clocks_fields(&a, &b, &left, &right).unwrap();
        }
        for (lhs, right) in [
            (&self.locale, &rhs.locale),
            (&self.time_zone, &rhs.time_zone),
        ] {
            let mut a = lhs.as_bytes().chunks(65536);
            let mut b = right.as_bytes().chunks(65536);
            loop {
                let left = a.next().unwrap_or_default();
                let right = b.next().unwrap_or_default();
                if !k::cp_clocks_field_page(
                    self.epoch_at_zero.to_bits(),
                    rhs.epoch_at_zero.to_bits(),
                    self.utc_offset.to_bits(),
                    rhs.utc_offset.to_bits(),
                    left,
                    right,
                )
                .unwrap()
                {
                    return false;
                }
                if left.is_empty() {
                    break;
                }
            }
        }
        true
    }
}
