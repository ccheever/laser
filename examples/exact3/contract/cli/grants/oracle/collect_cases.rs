/// Compare a sequence of files. A refused file leaves the prior prefix
/// visible. Reuse its unpublished space on the next attempt.
#[derive(Default)]
struct Batch {
    text: Vec<u8>,
    rows: Vec<u32>,
    cursor: [u32; 2],
}

impl Batch {
    fn append(&mut self, case: usize, raw: &[u8], ts: bool, want: Option<&[reference::Lit]>) {
        if case % 8 == 0 {
            self.cursor = [0, 0];
        }
        let [pos, at] = self.cursor.map(|n| n as usize);
        let prefix = self.text[..pos].to_vec();
        let prior = self.rows[..at].to_vec();
        let n = raw.len();
        self.text.resize(pos + n, 0);
        self.rows.resize(at + 2 * n, 0);
        let result = collect::cli_grant_collect(
            raw,
            ts,
            &mut vec![0; n],
            &mut vec![0; n + 1],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut self.rows,
            &mut self.text,
            &mut self.cursor,
        );
        let got = result.unwrap_or_else(|e| panic!("{case} {raw:?} {ts} {e:?}"));
        assert_eq!(&self.text[..pos], prefix, "{case} {raw:?}");
        assert_eq!(&self.rows[..at], prior, "{case} {raw:?}");
        let mut end = pos;
        let mut stop = at;
        if let Some(lits) = want {
            assert_eq!(got, 4 * lits.len() as i64, "{case} {raw:?} {ts}");
            for lit in lits {
                let next = end + lit.text.len();
                assert_eq!(
                    &self.rows[stop..stop + 4],
                    &[end as u32, next as u32, lit.joined as u32, lit.grant as u32],
                    "{case} {raw:?} {ts}"
                );
                assert_eq!(&self.text[end..next], lit.text.as_bytes(), "{case} {raw:?}");
                end = next;
                stop += 4;
            }
        } else {
            let code = if std::str::from_utf8(raw).is_err() {
                -3
            } else {
                -2
            };
            assert_eq!(got, code, "{case} {raw:?} {ts}");
        }
        assert_eq!(self.cursor, [end as u32, stop as u32], "{case} {raw:?}");
    }
}
