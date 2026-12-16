// Each history lends its backing slots only while the mutex is held.
// The K row owns the cursor. The companion byte slots live as long as the
// corresponding rows, including failed presentations with empty text.
pub(super) struct History {
    log: gm_history::GmPresentationLog,
    rows: Vec<gm_history::GmPresented>,
    errors: Vec<Vec<u8>>,
}

impl History {
    fn with_capacity(capacity: usize) -> Self {
        Self {
            log: Default::default(),
            rows: vec![Default::default(); capacity],
            errors: vec![Vec::new(); capacity],
        }
    }

    pub(super) fn push(&mut self, answer: Presented) {
        let slot = gm_history::gm_history_target(&self.log).unwrap();
        let (drawable_id, shown_bits) = answer
            .shown
            .as_ref()
            .map(|&(id, at)| (id as u64, at.to_bits()))
            .unwrap_or_default();
        let value = gm_history::GmPresented {
            submission: answer.submission.0,
            drawable_id,
            shown_bits,
            error: answer.shown.is_err().into(),
        };
        let text = answer
            .shown
            .as_ref()
            .err()
            .map_or(&[][..], |s| s.as_bytes());
        let mut owned = vec![0; text.len()];
        assert!(
            gm_history::gm_history_push(
                &mut self.log,
                &mut self.rows[slot as usize],
                slot,
                &value,
                text,
                &mut owned,
            )
            .unwrap()
        );
        self.errors[slot as usize] = owned;
    }

    fn snapshot(&self) -> Vec<Presented> {
        let mut order = vec![0; self.log.count as usize];
        assert!(gm_history::gm_history_snapshot(&self.log, &mut order).unwrap());
        order
            .into_iter()
            .map(|slot| {
                let row = self.rows[slot as usize];
                let shown = if row.error == 0 {
                    Ok((row.drawable_id as usize, f64::from_bits(row.shown_bits)))
                } else {
                    Err(String::from_utf8(self.errors[row.error as usize - 1].clone()).unwrap())
                };
                Presented {
                    submission: SubmissionId(row.submission),
                    shown,
                }
            })
            .collect()
    }
}
