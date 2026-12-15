use super::{Parts, Run};
use crate::{k, maintenance::Job, Options};

impl<F> super::Native<F> {
    pub fn rewrite_work(&self) -> (u64, u64, bool) {
        let Some(parts) = &self.parts else {
            return (0, 0, false);
        };
        let merge = parts.merge_job(&self.store.options);
        let source = k::sw_native_work(
            merge.is_some(),
            parts.relocating.is_some(),
            merge.is_none() && parts.binds(),
            merge.is_none() && parts.values_owed(),
            merge.is_none() && parts.cleaning_owed(),
        )
        .unwrap();
        let bytes = match source {
            0 => 0,
            1 => parts.merge_bytes(merge.unwrap()),
            2 => parts.relocation_bytes(),
            3 => parts.cleaning_bytes(),
            _ => unreachable!(),
        };
        let advanced = merge
            .and(parts.holder.as_ref())
            .map_or(0, super::hold::Holder::merge_calls);
        let calls = k::sw_native_calls(bytes, parts.stop(), advanced).unwrap();
        (
            bytes,
            calls,
            k::sw_native_full(
                true,
                parts.list.len() as u32,
                self.store.options.list_runs as u32,
            )
            .unwrap(),
        )
    }
}
impl Parts {
    fn weights(&self) -> [[u64; 5]; 7] {
        let mut rows = [[0; 5]; 7];
        for (row, r) in rows.iter_mut().zip(&self.list) {
            *row = [
                r.sums.bytes,
                r.sums.values,
                r.sums.rows,
                r.sums.deletes,
                r.adjacent.get(),
            ];
        }
        rows
    }
    fn plain(&self) -> bool {
        #[cfg(any(test, feature = "observe"))]
        {
            self.seed == super::Seed::PartBytesOnly
        }
        #[cfg(not(any(test, feature = "observe")))]
        {
            false
        }
    }
    fn merge_bytes(&self, job: Job) -> u64 {
        let (mut done, mut count, mut pinned) = (0, 0, false);
        if job.to > job.from {
            if let (Some(merge), Some(parts)) =
                (&self.merging, &*self.list[job.to - 1].held.borrow())
            {
                count = parts.len() as u32;
                pinned = true;
                let mut state = [0; 3];
                let mut last = &[][..];
                loop {
                    let pos =
                        k::sw_table_search(&mut state, count, &merge.after, last, false).unwrap();
                    if pos == u32::MAX {
                        done = state[1];
                        break;
                    }
                    last = &parts[pos as usize].last;
                }
            }
        }
        k::sw_native_merge_bytes(
            self.weights()[..self.list.len()].as_flattened(),
            job.from as u32,
            job.to as u32,
            done,
            count,
            pinned,
        )
        .unwrap()
    }
    pub(crate) fn level(&self, run: &Run, options: &Options) -> u8 {
        k::sw_native_level(
            run.sums.bytes,
            run.sums.values,
            options.level_bytes,
            options.level_ratio.get(),
            self.plain(),
        )
        .unwrap() as u8
    }
    fn job_at(&self, o: &Options, at: usize) -> Option<Job> {
        let options = [
            o.level_bytes,
            o.level_ratio.get(),
            o.level_deletes,
            o.level_deletes_share.get(),
            o.list_runs as u64,
            self.plain() as u64,
        ];
        let (active, start, end) = self.merging().map_or((0, 0, 0), |j| {
            (if j.frozen { 2 } else { 1 }, j.from as u32, j.to as u32)
        });
        let mut jobs = [0; 6];
        assert!(k::sw_native_jobs(
            self.weights()[..self.list.len()].as_flattened(),
            &options,
            active,
            start,
            end,
            &mut jobs
        )
        .unwrap());
        (jobs[at] != 0).then(|| Job {
            frozen: jobs[at] == 2,
            from: jobs[at + 1] as usize,
            to: jobs[at + 2] as usize,
        })
    }
    pub(crate) fn flush_job(&self, options: &Options) -> Option<Job> {
        self.job_at(options, 3)
    }
    pub(crate) fn merge_job(&self, options: &Options) -> Option<Job> {
        self.job_at(options, 0)
    }
}
