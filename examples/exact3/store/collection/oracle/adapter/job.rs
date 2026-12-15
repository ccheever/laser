impl Job {
    pub(crate) fn encode(&self) -> Result<Vec<u8>, Refusal> {
        let cur = &self.cursor;
        let (tag, search, generation): (u32, &[u8], u64) = match &cur.search {
            Search::Start => (0, &[], 0),
            Search::After(k) => (1, k, 0),
            Search::Found(v) => (2, &v.key, v.generation),
            Search::End => (3, &[], 0),
            Search::Done => (4, &[], 0),
            Search::Right => (5, &[], 0),
        };
        let span = &self.span;
        let (point, version) = cur
            .point
            .as_ref()
            .map_or((&[][..], 0), |p| (&p.key, p.generation));
        let position = cur.position.as_deref().unwrap_or_default();
        let mut dst = vec![
            0;
            64 + span.prefix.len()
                + span.lo.len()
                + span.hi.len()
                + point.len()
                + position.len()
                + search.len()
        ];
        let n = col_boundary::col_job_write(
            &span.prefix,
            &span.lo,
            &span.hi,
            self.displaced,
            point,
            version,
            cur.point.is_some(),
            position,
            cur.position.is_some(),
            tag,
            search,
            generation,
            &mut dst,
        )
        .unwrap();
        if n == 0 {
            return Err(Refusal::DamagedStore);
        }
        dst.truncate(n as usize);
        Ok(dst)
    }
    fn decode(input: &[u8], generation: u64) -> Result<Self, Refusal> {
        let mut i = [0u32; 13];
        let mut w = [0; 3];
        if !col_boundary::col_job_read(input, generation, &mut i, &mut w).unwrap() {
            return Err(Refusal::DamagedStore);
        }
        let take = |n: usize| input[i[n] as usize..][..i[n + 1] as usize].to_vec();
        let point = (i[6] != 0).then(|| Change {
            key: take(6),
            generation: w[1],
        });
        let position = (i[8] != 0).then(|| take(8));
        let search = match i[12] {
            0 => Search::Start,
            1 => Search::After(take(10)),
            2 => Search::Found(Change {
                key: take(10),
                generation: w[2],
            }),
            3 => Search::End,
            4 => Search::Done,
            5 => Search::Right,
            _ => unreachable!(),
        };
        let mut job = Job::new(
            SpanKeys {
                prefix: take(0),
                lo: take(2),
                hi: take(4),
            },
            w[0],
        );
        job.cursor = Cursor {
            point,
            position,
            search,
        };
        Ok(job)
    }
}
