impl<'a, Row: Copy> Change<'_, 'a, Row> {
    pub fn diffs<'r, R: Reads<'a, Row = Row>>(
        &'r self,
        reads: &'r R,
    ) -> impl Iterator<Item = (u32, Option<Value<'a>>, Value<'a>)> + 'r {
        // A value crossing this boundary is an opaque loan. The new values
        // live in the proposal slice, and the single old loan lives in next().
        let mut ev = [0; 452];
        ev[5] = self.proposals.len() as u64;
        for (i, p) in self.proposals.iter().enumerate() {
            let at = 136 + 4 * i;
            ev[at..at + 4].copy_from_slice(&[p.group as u64, p.field as u64, 1, i as u64]);
        }
        let mut cursor = 0;
        core::iter::from_fn(move || {
            let mut result = [0; 6];
            let group = self.group as u32;
            match ffi::op_diff(true, &[], &[], &ev, group, cursor, &mut result).unwrap() {
                25 => return None,
                23 => {}
                code => panic!("unexpected diff request {code}"),
            }
            let old = reads.field(self.row, result[1] as u32);
            let reply = [old.is_some() as u64, 0];
            assert_eq!(
                ffi::op_diff(true, &[], &reply, &ev, group, cursor, &mut result).unwrap(),
                0
            );
            cursor = result[0] as u32;
            let before = match result[2] {
                0 => None,
                1 => old,
                _ => unreachable!(),
            };
            Some((
                result[1] as u32,
                before,
                self.proposals[result[5] as usize].value,
            ))
        })
    }
}
