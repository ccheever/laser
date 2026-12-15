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
            step = hw_load(
                &mut w,
                bytes,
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
                    ))
                }
            }
        }
    }
    pub(super) fn capture(&mut self, at: WallTime) -> Result<Vec<u8>, Refusal> {
        self.healthy()?;
        if !hw_save(&mut self.w, at.0, false).unwrap() {
            return Err(err(
                "save predates the last capture; retain the newer envelope",
            ));
        }
        let sim = self.session.save_whole().map_err(sr)?;
        let queue = self.queue.snapshot()?;
        let settings = self.session.settings().encode();
        let record = self.publications.snapshot()?;
        let n = hw_size(
            sim.len() as u64,
            settings.len() as u64,
            queue.len() as u64,
            record.len() as u64,
        )
        .unwrap();
        if n == 0 || n > u32::MAX as u64 {
            return Err(err(
                "save section is too large; reduce saved state or content",
            ));
        }
        let mut result = vec![0; n as usize];
        assert_eq!(
            hw_write(&self.w, at.0, &sim, &settings, &queue, &record, &mut result).unwrap() as u64,
            n
        );
        self.release()?;
        hw_save(&mut self.w, at.0, true).unwrap();
        Ok(result)
    }
}
