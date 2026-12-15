use crate::k;

fn projected(frozen: bool, p: [u32; 2]) -> Job {
    Job {
        frozen,
        from: p[0] as usize,
        to: p[1] as usize,
    }
}

impl<F: FileLayer + FileInventory, L> WebStore<F, L> {
    fn projected_runs(&self) -> [[u64; 6]; 7] {
        let mut r = [[0; 6]; 7];
        for (row, run) in r.iter_mut().zip(&self.runs) {
            *row = [
                run.file.length,
                run.data_bytes(),
                run.max_key as u64,
                run.rows,
                run.deletes,
                run.adjacent.get(),
            ];
        }
        r
    }

    fn policy(&self) -> [u64; 17] {
        let o = &self.options;
        let mut s = [0; 17];
        s[0] = o.level_bytes;
        s[1] = o.level_ratio.get();
        s[2] = o.level_deletes;
        s[3] = o.level_deletes_share.get();
        s[4] = o.list_runs as u64;
        s[5] = self.rewrite.as_ref().map_or(0, |f| f.job.to as u64);
        s[6] = self
            .merge
            .as_ref()
            .map_or(self.runs.len() as u64, |m| m.job.from as u64);
        s[7] = self
            .merge
            .as_ref()
            .map_or(0, |m| if m.reserve == 0 { 2 } else { 1 });
        s[8] = self.rows.longest.max(self.frozen.longest) as u64;
        s[9] = self.log.end;
        s[10] = self.frozen_extent;
        s[11] = self.charge(self.log.end, 0, 0, false)[0];
        #[cfg(test)]
        {
            s[12] = match self.defect {
                Defect::NeverMergesDown => 1,
                Defect::FlushIntoNewest => 2,
                Defect::DeletesStay => 3,
                Defect::OwesByCount => 4,
                Defect::StretchAlone => 5,
                Defect::OwingMergesDownFirst => 6,
                Defect::NewestOwingPairs => 7,
                Defect::JoinsAtFour => 8,
                Defect::RefusedTakesFewer => 9,
                _ => 0,
            };
            if let Some(job) = self.plan {
                s[13] = if job.frozen { 1 } else { 2 };
                s[14] = job.from as u64;
                s[15] = job.to as u64;
            }
            s[16] = self.chosen as u64;
        }
        s
    }
}
