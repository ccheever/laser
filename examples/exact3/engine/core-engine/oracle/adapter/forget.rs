    fn forget_turns(&mut self, before: u64) {
        let mut step = 0;
        #[cfg(all(feature = "development", not(exact_core_no_std), not(exact_core_product)))]
        let mut forgotten = None;
        loop {
            step = ce_bindings::ce_forget_next(
                step, cfg!(not(exact_core_no_std)), cfg!(feature = "development"),
                cfg!(exact_core_product), self.session.is_some(),
            ).unwrap();
            match step {
                0 => return,
                1 => {
                    let _amount = self.log.forget(before);
                    #[cfg(all(feature = "development", not(exact_core_no_std), not(exact_core_product)))]
                    {
                        forgotten = Some(_amount);
                    }
                }
                #[cfg(all(feature = "development", not(exact_core_no_std), not(exact_core_product)))]
                2 => self.forget_dev_details(forgotten.unwrap()),
                3 => self.session.as_mut().unwrap().forget_outcomes(),
                other => panic!("invalid forget action {other}"),
            }
        }
    }
