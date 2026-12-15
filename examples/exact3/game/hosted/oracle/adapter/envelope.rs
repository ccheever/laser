use super::*;
use exact_game_session::PlayerSettings;

impl HostedWorld {
    pub fn into_made(
        self,
        kept: Option<&[u8]>,
        now: WallTime,
    ) -> Result<Made<DeviceEvent>, Refusal> {
        self.into_made_with(kept, now, |w| w)
    }
    pub fn into_made_with<E, W: World<E> + 'static>(
        mut self,
        kept: Option<&[u8]>,
        now: WallTime,
        wrap: impl FnOnce(Self) -> W,
    ) -> Result<Made<E>, Refusal> {
        let load = kept.map(|b| self.load(b, now)).transpose();
        let health = load
            .as_ref()
            .err()
            .map(|_| self.session.healthy().map_err(sr))
            .transpose();
        let occupancy = self.queue.occupancy();
        match hw_made(load.is_err(), health.is_ok()).unwrap() {
            0 => Ok(Made::Ready {
                occupancy,
                world: Box::new(wrap(self)),
            }),
            1 => Ok(Made::SetAside {
                occupancy,
                fresh: Box::new(wrap(self)),
                why: load.unwrap_err(),
            }),
            _ => Err(health.unwrap_err()),
        }
    }
    fn load(&mut self, bytes: &[u8], now: WallTime) -> Result<(), Refusal> {
        let mut w = self.w;
        let mut span = [0; 2];
        let mut sim = &[][..];
        let mut settings = None;
        let mut queue = None;
        let mut fields = None;
        let mut step = 0;
        loop {
            let rest = &bytes[span[1] as usize..];
            step = hw_load(
                &mut w,
                &rest[..rest.len().min(31)],
                bytes.len() as u64,
                now.0,
                &mut span,
                step,
                self.session.reading(),
            )
            .unwrap();
            let section = || &bytes[span[0] as usize..span[1] as usize];
            match step {
                1 => sim = section(),
                2 => settings = Some(PlayerSettings::decode(section()).map_err(sr)?),
                3 => {
                    queue = Some(InputQueue::restore(section())?);
                }
                10 => {
                    let mut scratch = InputQueue::<DeviceEvent>::restore(section())?;
                    scratch
                        .run(HostTime(0), self.hz(), 1, |_, batch| {
                            for (_, msg) in batch {
                                if let Message::Post(text) = msg {
                                    command(&w, self.post, text)?;
                                }
                            }
                            Ok(())
                        })
                        .map_err(|f| f.why)?;
                }
                4 => fields = Some(self.publications.snapshot_in(section())?),
                5 => self.session.load(sim).map_err(sr)?,
                6 => self
                    .session
                    .restore_settings(settings.take().unwrap())
                    .map_err(sr)?,
                7 => self.session.resume_live().map_err(sr)?,
                8 => self.session.device(DeviceEvent::Focus(false)).map_err(sr)?,
                9 => self.session.discard_confirmed().map_err(sr)?,
                11 => {
                    self.w = w;
                    self.queue = queue.unwrap();
                    #[cfg(feature = "dev-observer")]
                    {
                        self.dev.saved[0] = self.queue.occupancy().entries as u64;
                    }
                    self.publications.restore(fields.unwrap());
                    return Ok(());
                }
                _ => {
                    return Err(err(
                        "invalid hosted save envelope; keep the original aside and start fresh",
                    ));
                }
            }
        }
    }
    pub(super) fn capture(&mut self, at: WallTime) -> Result<Vec<u8>, Refusal> {
        self.healthy()?;
        let mut parts = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
        let mut result = Vec::new();
        let mut step = 0;
        loop {
            step = hw_capture(&mut self.w, at.0, step).unwrap();
            match step {
                0 => return Ok(result),
                1 => parts[0] = self.session.save_whole().map_err(sr)?,
                2 => parts[2] = self.queue.snapshot()?,
                3 => parts[1] = self.session.settings().encode(),
                4 => parts[3] = self.publications.snapshot()?,
                5 => {
                    let mut fixed = [0; 43];
                    let mut offsets = [0; 4];
                    let lengths = parts.each_ref().map(|p| p.len() as u64);
                    let n = hw_write(&self.w, at.0, &lengths, &mut fixed, &mut offsets).unwrap();
                    if n == 0 {
                        return Err(err(
                            "save section is too large; reduce saved state or content",
                        ));
                    }
                    result.resize(n as usize, 0);
                    result[..27].copy_from_slice(&fixed[..27]);
                    for ((payload, offset), size) in
                        parts.iter().zip(offsets).zip(fixed[27..].chunks_exact(4))
                    {
                        let start = offset as usize;
                        result[start - 4..start].copy_from_slice(size);
                        result[start..start + payload.len()].copy_from_slice(payload);
                    }
                }
                6 => self.release()?,
                _ => {
                    return Err(err(
                        "save predates the last capture; retain the newer envelope",
                    ));
                }
            }
        }
    }
}
