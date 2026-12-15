impl Pending {
    fn xtc_finish<F: FnOnce()>(&self, app: &File, commit: &mut Commit<F>) -> Result<()> {
        let mut job = [0; 9];
        let mut displaced = Err(Errno::NOENT);
        let mut errors: [Option<crate::Refusal>; 33] = std::array::from_fn(|_| None);
        let mut op = crate::xtc::xtc_client_exchange(0, 0, 0, &mut job).unwrap();
        loop {
            let ticket = job[1];
            let mut status = 0;
            let mut error = None;
            match op {
                0 => {
                    let mut held = || errors[job[4] as usize].take().unwrap();
                    return match job[3] {
                        0 => Ok(()),
                        1 => Err(self.saved_file()),
                        2 => Err(changed()),
                        3 => Err(held()),
                        4 => Err(self.unrestored(held())),
                        5 => Err(self.cleanup_pending(app, held())),
                        _ => unreachable!(),
                    };
                }
                1 => {
                    displaced = Identity::named(app, &self.stage);
                    status = match displaced {
                        Ok(id) if id == self.stamp.identity => 1,
                        Ok(_) => 0,
                        Err(Errno::NOENT) => 2,
                        Err(_) => 3,
                    };
                }
                2 => status = u32::from(!self.stamp.matches(app, &self.stage)),
                3 => status = u32::from(!self.stamp.matches(app, APP_NAME)),
                4 => status = u32::from(!self.original.matches(app, &self.stage)),
                5 => error = self.confirm_checkpoint(app).err(),
                6 => error = release::sync_after_replace(app, APP_NAME).err(),
                7 => error = self.exchange(app).err(),
                8 => {
                    status = u32::from(Identity::named(app, &self.stage) != Ok(self.stamp.identity))
                }
                9 => status = u32::from(Identity::named(app, APP_NAME) != displaced),
                10 => error = app.sync_all().map_err(io).err(),
                11 => error = remove(app, &self.stage).err(),
                12 => error = remove(app, PENDING).err(),
                13 => commit.disarm(),
                _ => unreachable!(),
            }
            if error.is_some() {
                status = 1;
                errors[ticket as usize] = error;
            }
            op = crate::xtc::xtc_client_exchange(1, ticket, status, &mut job).unwrap();
        }
    }
}
