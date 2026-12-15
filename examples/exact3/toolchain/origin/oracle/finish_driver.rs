impl PreparedOriginTrust {
    fn xtc_stage_flags(&self) -> u32 {
        u32::from(self.trust_fd.is_some())
            | u32::from(self.root_stage.is_some()) << 1
            | u32::from(self.targets_stage.is_some()) << 2
            | u32::from(self.timestamp_stage.is_some()) << 3
    }
    fn xtc_preserve(
        &mut self,
        cause: Refusal,
        t: Option<String>,
        ts: Option<String>,
        exposed: bool,
    ) -> Refusal {
        let mut names = Vec::new();
        let mut ends = [0; 4];
        let mut present = 0;
        for (i, item) in [
            t.as_ref(),
            self.targets_stage.as_ref(),
            ts.as_ref(),
            self.timestamp_stage.as_ref(),
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(s) = item {
                present |= 1 << i;
                names.extend_from_slice(s.as_bytes());
            }
            ends[i] = u32::try_from(names.len()).unwrap();
        }
        let write = |release: &mut [u32], out: &mut [u8]| {
            crate::xtc::xtc_origin_forward(
                self.root_version,
                exposed,
                present,
                cause.reason.as_bytes(),
                &names,
                &ends,
                release,
                out,
            )
            .unwrap() as usize
        };
        let mut release = [0];
        let mut out = vec![0; write(&mut release, &mut [])];
        let n = write(&mut release, &mut out);
        assert!(n > 0 && n <= out.len());
        if release[0] & 2 != 0 {
            self.targets_stage.take();
        }
        if release[0] & 8 != 0 {
            self.timestamp_stage.take();
        }
        refuse("toolchain.io", std::str::from_utf8(&out[..n]).unwrap())
    }
    fn xtc_end(
        &mut self,
        kind: u32,
        origin: Option<&File>,
        dest: &str,
        exposed: bool,
        sync: &mut impl FnMut(&File, &str) -> Result<()>,
        observed: bool,
        mut observer: impl FnMut(u32, &str) -> Result<()>,
    ) -> Result<()> {
        let flags = self.xtc_stage_flags() | (u32::from(observed) << 4);
        let mut job = [0; 6];
        let mut op = crate::xtc::xtc_origin_finish(kind, flags, false, 0, true, &mut job).unwrap();
        let mut moved = None;
        let mut failure = None;
        while op != 0 {
            let trust = self.trust_fd.as_ref().unwrap();
            let result = match op {
                1 | 2 => {
                    moved = if op == 1 {
                        self.targets_stage.take()
                    } else {
                        self.timestamp_stage.take()
                    };
                    renameat(trust, moved.as_deref().unwrap(), trust, dest).map_err(io)
                }
                3 | 5 => observer(op, dest),
                4 => sync(trust, dest),
                6 => sync(origin.unwrap(), TRUST_SUBDIR),
                7 | 9 => observer(op, TRUST_SUBDIR),
                8 => cleanup_stale_stage_files(trust, self.root_version),
                10..=12 => {
                    let name = match op {
                        10 => self.root_stage.take(),
                        11 => self.targets_stage.take(),
                        _ => self.timestamp_stage.take(),
                    }
                    .unwrap();
                    unlinkat(trust, name.as_str(), AtFlags::empty()).map_err(io)
                }
                _ => unreachable!(),
            };
            op = crate::xtc::xtc_origin_finish(kind, flags, true, job[1], result.is_ok(), &mut job)
                .unwrap();
            if let Err(e) = result {
                failure = Some(e);
            }
        }
        if job[2] == 0 {
            return Ok(());
        }
        let (t, ts) = match job[5] {
            0 => (None, None),
            1 => (moved, None),
            2 => (None, moved),
            _ => unreachable!(),
        };
        Err(self.xtc_preserve(failure.unwrap(), t, ts, exposed))
    }
}

#[cfg(test)]
fn xtc_observe(op: u32) -> InstallOp {
    match op {
        3 => InstallOp::StageRename,
        5 => InstallOp::StageSync,
        7 => InstallOp::OriginDirSync,
        9 => InstallOp::CleanupStale,
        _ => unreachable!(),
    }
}
