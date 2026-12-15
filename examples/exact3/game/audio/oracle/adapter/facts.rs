fn from(w: u64) -> f32 {
    f32::from_bits(w as u32)
}
fn bits(x: f32) -> u64 {
    x.to_bits() as u64
}
impl AudioFacts {
    pub fn from_rendered(rendered: &Rendered) -> Self {
        let mut levels = vec![];
        let ids: Vec<u64> = rendered.levels.iter().map(|(id, _)| id.0).collect();
        let selected = crate::k::ga_master_index(&ids).unwrap();
        if let Some((_, master)) = rendered.levels.get(selected as usize) {
            for l in master {
                levels.extend([bits(l.peak), bits(l.rms), l.clipped as u64, l.silent as u64]);
            }
        }
        let onsets: Vec<_> = rendered.sounds.iter().map(|s| s.onset).collect();
        let mut w = [0; 15];
        crate::k::ga_facts(
            rendered.rate,
            &rendered.samples,
            &levels,
            &onsets,
            rendered.dropped.len().try_into().unwrap(),
            rendered.late.len().try_into().unwrap(),
            &mut w,
        )
        .unwrap();
        Self {
            rate: w[0] as _,
            frame_count: w[1] as _,
            duration_seconds: from(w[2]),
            peak_linear: from(w[3]),
            peak_dbfs: from(w[4]),
            rms_linear: from(w[5]),
            rms_dbfs: from(w[6]),
            clipped_samples: w[7],
            silent: w[8] != 0,
            dc_offset: from(w[9]),
            loop_seam_delta: from(w[10]),
            first_onset_sample: (w[14] != 0).then_some(w[11]),
            dropped_voices: w[12] as _,
            late_commands: w[13] as _,
        }
    }
    pub fn check(&self, e: &AudioExpect) -> Result<(), Vec<String>> {
        let flags = [
            e.no_clipping,
            e.require_audible,
            e.max_loop_seam.is_some(),
            e.max_dc_offset.is_some(),
            e.max_dropped_voices.is_some(),
            e.max_late_commands.is_some(),
            e.max_onset_latency.is_some(),
        ];
        let mask = flags
            .into_iter()
            .enumerate()
            .fold(0, |m, (i, b)| m | ((b as u64) << i));
        let (trigger, limit) = e.max_onset_latency.unwrap_or_default();
        let f = [
            self.rate as u64,
            self.frame_count as u64,
            bits(self.duration_seconds),
            bits(self.peak_linear),
            bits(self.peak_dbfs),
            bits(self.rms_linear),
            bits(self.rms_dbfs),
            self.clipped_samples,
            self.silent as u64,
            bits(self.dc_offset),
            bits(self.loop_seam_delta),
            self.first_onset_sample.unwrap_or_default(),
            self.dropped_voices as u64,
            self.late_commands as u64,
            self.first_onset_sample.is_some() as u64,
        ];
        let expect = [
            mask,
            bits(e.max_loop_seam.unwrap_or_default()),
            bits(e.max_dc_offset.unwrap_or_default()),
            e.max_dropped_voices.unwrap_or_default() as u64,
            e.max_late_commands.unwrap_or_default() as u64,
            trigger,
            limit,
        ];
        let mut bytes = [0; 2048];
        let mut spans = [0; 16];
        let count = crate::k::ga_findings(&f, &expect, &mut bytes, &mut spans).unwrap();
        match count {
            0 => Ok(()),
            u32::MAX => unreachable!("insufficient finding space"),
            n => Err(spans
                .chunks_exact(2)
                .take(n as _)
                .map(|span| {
                    let off = span[0] as usize;
                    std::str::from_utf8(&bytes[off..][..span[1] as usize])
                        .unwrap()
                        .to_owned()
                })
                .collect()),
        }
    }
}
